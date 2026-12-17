#!/usr/bin/env python3
"""Run one channel rule module on the local Certora Soroban Prover.

Mirrors `certora-cvlr prove` (which is cloud-only): same wasm target, features, release-profile
overrides, link args and SOROBAN_BASE_CONF settings, minus `prover_version`/`server`.
Runs inside the image of certora/local/Dockerfile. Start it with certora/local/prove.sh.

usage: run_local.py <project_root> <module> [rule ...]
Environment: LOOP_ITER sets the loop bound (default 3). MAX_RULES sets the number of rules that run
at the same time (default: one for each CPU). CARGO_TARGET_DIR sets the build directory.
The exit code is 0 only if the report of this run shows that each requested rule is verified. Each
assertion rule must also have a passed sanity check. Each satisfy rule must have a witness.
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
known = sorted(set(rules))
unknown = [r for r in only_rules if r not in known]
if unknown:
    print(f"unknown rule(s) for module {module}:", *unknown, sep="\n  ")
    print("rules in this build:", *known, sep="\n  ")
    sys.exit(2)
rules = sorted(set(only_rules)) or known
if not rules:
    sys.exit(f"module {module} has no rules")
print("rules:", *rules, sep="\n  ")

conf = {
    "smt_timeout": "6000",
    "rule_sanity": "advanced",
    "precise_bitwise_ops": True,
    # The bound is 3. optimistic_loop is off. Thus, a bound that is too low causes a violated
    # unwinding assertion, not a weaker pass.
    "loop_iter": os.environ.get("LOOP_ITER", "3"),
    "optimistic_loop": False,
    "build_script": str(build_script),
    "msg": f"channel {module} (local)",
    "rule": rules,
    # Speed only, no effect on what a VERIFIED result proves:
    # -depth 0: one query per rule. Splitting cost more than it saved here: a split is not easier
    #   than its parent, and each split adds the time to make its query.
    # -solver: the solver configurations that won the queries of these rules. Fewer solvers in
    #   each race leave the CPUs to the solver that wins (bitwuzla on the long proofs). The image
    #   has no yices or cvc4, so the default race also started solvers that do not exist.
    "prover_args": ["-depth 0", "-solver [bitwuzla:def,z3:def,z3:arith2]"]
    # MAX_RULES: the number of rules that run at the same time (default: one for each CPU).
    + ([f"-maxConcurrentRules {os.environ['MAX_RULES']}"] if os.environ.get("MAX_RULES") else []),
}
conf_path = out / f"{module}.conf"
conf_path.write_text(json.dumps(conf, indent=2))

# The reports must come from this run. Record the report directories that exist before the run.
earlier = set(out.glob("emv-*"))
env = dict(os.environ)
env.pop("CERTORAKEY", None)
log = out / "prover.log"
with log.open("w") as fh:
    prover = subprocess.run(
        [sys.executable, str(CERTORA / "certoraSorobanProver.py"), str(conf_path)],
        cwd=out, env=env, stdout=fh, stderr=subprocess.STDOUT,
    )
print(f"log: {log.relative_to(project)} (prover exit code {prover.returncode})")
fresh = sorted(set(out.glob("emv-*")) - earlier, key=lambda p: p.stat().st_mtime)
reports = fresh[-1] / "Reports" if fresh else None
if reports is None or not (reports / "output.json").is_file():
    print("This run wrote no report. The end of the prover log follows:")
    print(log.read_text()[-3000:])
    sys.exit(1)
print(f"reports: {reports.relative_to(project)}")


def tree_status(reports):
    """The last tree-view snapshot of the prover. It has one ROOT node for each rule."""
    snapshots = sorted(reports.glob("treeView/treeViewStatus_*.json"),
                       key=lambda p: int(p.stem.rsplit("_", 1)[1]))
    if not snapshots:
        return {}
    return {node["name"]: node for node in json.loads(snapshots[-1].read_text()).get("rules", [])}


def nodes(node):
    yield node
    for child in node.get("children") or []:
        yield from nodes(child)


STATIC = "determined without running SMT solver"
SANITY_CHECK = "rule_not_vacuous_tac"


def verdict(rule, output, roots):
    """Return (passed, text). A rule passes only if the prover summary and all nodes of the rule
    tree show VERIFIED.

    An assertion rule must also have the sanity check `rule_not_vacuous_tac` below its `Assertions`
    node. A satisfy rule (`cvlr_satisfy!`) has no sanity check. The prover shows it as a root with a
    passed "Property satisfied" child node. The witness itself shows that the end of the rule is
    reachable.
    """
    summary = output.get(rule)
    root = roots.get(rule)
    if root is None:
        return False, f"MISSING (output.json: {summary})"
    tree = list(nodes(root))
    failed = sorted({str(n.get("status")) for n in tree if n.get("status") != "VERIFIED" or n.get("isRunning")})
    if summary != "SUCCESS" or failed:
        return False, f"NOT VERIFIED (output.json: {summary}; root: {root.get('status')}; other node statuses: {', '.join(failed) or 'none'})"
    children = root.get("children") or []
    asserts = [c for c in children if c.get("nodeType") == "ASSERT_SUBRULE_AUTO_GEN"]
    if asserts:
        unsanitized = [c["name"] for c in asserts
                       if not any(g.get("nodeType") == "SANITY" and g.get("name") == SANITY_CHECK
                                  for g in c.get("children") or [])]
        if unsanitized:
            return False, f"NO SANITY RESULT ({', '.join(unsanitized)})"
        if any(STATIC in e.get("message", "") for n in tree for e in n.get("errors") or []):
            # The prover proved the assertions before the SMT step. The sanity check passed also.
            return True, "VERIFIED (no SMT query was necessary)"
        return True, "VERIFIED"
    if children and all(c.get("nodeType") == "VIOLATED_ASSERT" and str(c.get("name")).startswith("Property satisfied")
                        for c in children):
        return True, "VERIFIED (satisfy rule: witness found)"
    return False, f"UNRECOGNIZED RESULT SHAPE (child nodes: {', '.join(str(c.get('nodeType')) for c in children)})"


output = json.loads((reports / "output.json").read_text()).get("rules", {})
roots = tree_status(reports)
verdicts = {rule: verdict(rule, output, roots) for rule in rules}
for rule in rules:
    print(f"  {verdicts[rule][1]}  {rule}")
passed = sum(ok for ok, _ in verdicts.values())
print(f"{passed} of {len(rules)} rules verified")
sys.exit(0 if passed == len(rules) and prover.returncode == 0 else 1)
