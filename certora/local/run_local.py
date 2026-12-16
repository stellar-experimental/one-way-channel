#!/usr/bin/env python3
"""Run one channel rule module on the local Certora Soroban Prover.

Mirrors `certora-cvlr prove` (which is cloud-only): same wasm target, features, release-profile
overrides, link args and SOROBAN_BASE_CONF settings, minus `prover_version`/`server`.
Runs inside the image of certora/local/Dockerfile; start it with certora/local/prove.sh.

usage: run_local.py <project_root> <module> [rule ...]
"""

import json
import os
import subprocess
import sys
from pathlib import Path

CERTORA = Path(os.environ["CERTORA"])
TOOLCHAIN = "1.95.0"
TARGET = "wasm32v1-none"

project = Path(sys.argv[1]).resolve()
module = sys.argv[2]
only_rules = sys.argv[3:]
out = project / "certora_out" / module
out.mkdir(parents=True, exist_ok=True)

cargo_argv = [
    "cargo", f"+{TOOLCHAIN}", "rustc", "-p", "channel", "--lib", "--target", TARGET, "--release",
    "--config", "profile.release.strip=false", "--config", "profile.release.debug=2",
    "--features", f"certora certora_unit_{module}",
]
target_dir = Path(os.environ.get("CARGO_TARGET_DIR", project / "target"))
wasm = target_dir / TARGET / "release" / "channel.wasm"

# certoraSorobanProver runs this build script and reads the manifest from its stdout.
build_script = out / "build.py"
build_script.write_text(f"""#!/usr/bin/env python3
import json, subprocess, sys
r = subprocess.run({cargo_argv!r} + ["--", "-C", "link-arg=--allow-undefined"],
                   capture_output=True, text=True, cwd={str(project)!r})
sys.stderr.write(r.stderr)
print(json.dumps({{"project_directory": {str(project)!r},
                  "executables": {os.path.relpath(wasm, project)!r},
                  "sources": ["Cargo.toml", "Cargo.lock", "**/*.rs"],
                  "success": r.returncode == 0}}))
sys.exit(r.returncode)
""")
build_script.chmod(0o755)

built = subprocess.run([sys.executable, str(build_script)], capture_output=True, text=True)
if built.returncode != 0:
    sys.exit(f"build failed:\n{built.stderr}")

# The rule list: NUL-terminated names in the wasm's `certora_rules` custom section.
data = wasm.read_bytes()
def leb(buf, i):
    n = shift = 0
    while True:
        b = buf[i]; i += 1
        n |= (b & 0x7F) << shift; shift += 7
        if not b & 0x80:
            return n, i
rules, i = [], 8
while i < len(data):
    sid = data[i]; size, i = leb(data, i + 1); end = i + size
    if sid == 0:
        nlen, j = leb(data, i)
        if data[j:j + nlen] == b"certora_rules":
            rules += [r.decode() for r in data[j + nlen:end].split(b"\0") if r]
    i = end
rules = only_rules or sorted(set(rules))
print("rules:", *rules, sep="\n  ")

conf = {
    "smt_timeout": "6000",
    "rule_sanity": "advanced",
    "precise_bitwise_ops": True,
    # 3 covers the loop in token::Client::transfer that builds its 3-argument vector.
    "loop_iter": os.environ.get("LOOP_ITER", "3"),
    "optimistic_loop": False,
    "build_script": str(build_script),
    "msg": f"channel {module} (local)",
    "rule": rules,
}
conf_path = out / f"{module}.conf"
conf_path.write_text(json.dumps(conf, indent=2))

env = dict(os.environ)
env.pop("CERTORAKEY", None)
log = out / "prover.log"
with log.open("w") as fh:
    prover = subprocess.run(
        [sys.executable, str(CERTORA / "certoraSorobanProver.py"), str(conf_path)],
        cwd=out, env=env, stdout=fh, stderr=subprocess.STDOUT,
    )
reports = sorted(out.glob("emv-*/Reports"), key=lambda p: p.stat().st_mtime)[-1]
print(f"reports: {reports.relative_to(project)}\nlog: {log.relative_to(project)}")
results = json.loads((reports / "output.json").read_text()).get("rules", {})
for rule, verdict in sorted(results.items()):
    print(f"  {verdict if isinstance(verdict, str) else json.dumps(verdict)}  {rule}")
if not results:
    print(log.read_text()[-3000:])
sys.exit(prover.returncode)
