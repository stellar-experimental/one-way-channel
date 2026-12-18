#!/usr/bin/env python3
"""Print the call traces of a local Certora Prover run.

usage: cex.py <module> [rule_substring] [--all] [--lines N] [--reports <dir>]
       cex.py --reports <dir> [--all] [--lines N]
The script reads the latest certora_out/<module>/emv-*/Reports, which certora/local/prove.sh writes.
With --reports, it reads the given directory (an emv-* directory or its Reports directory).
It prints one label line for each trace: counterexample, sanity witness or satisfy witness.
Only a counterexample is a failure. The two witness kinds show that a rule is reachable.
If the run has a counterexample, the script skips the sanity witnesses. Use --all to show them.
By default, the script hides the SDK helper calls and keeps the last 60 lines of each trace.
Use --lines N to change the limit (0 = no limit). Use --all to show every line in full.
It runs on the host or in the image.
"""
import argparse
import glob
import json
from pathlib import Path

PROJECT = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description="Print the call traces of a local Certora Prover run.")
parser.add_argument("module", nargs="?", help="module name under certora_out (necessary without --reports)")
parser.add_argument("rule_substring", nargs="?", default="", help="show only the rules with this text in their name")
parser.add_argument("--all", action="store_true", help="show sanity witnesses and every trace line in full")
parser.add_argument("--lines", type=int, default=60, help="last lines to show for each trace (0 = no limit)")
parser.add_argument("--reports", metavar="DIR", help="read this report directory")
args = parser.parse_args()
want = args.rule_substring
if args.reports:
    reports = Path(args.reports).resolve()
    reports = reports / "Reports" if (reports / "Reports").is_dir() else reports
    if not reports.is_dir():
        parser.exit(1, f"no report directory at {reports}\n")
    if args.module and not want:
        print(f"note: {args.module!r} is the module. To show one rule, use: cex.py <module> <rule> --reports <dir>")
elif args.module:
    runs = sorted((PROJECT / "certora_out" / args.module).glob("emv-*/Reports"), key=lambda p: p.stat().st_mtime)
    if not runs:
        parser.exit(1, f"no report directory under certora_out/{args.module}\n")
    reports = runs[-1]
else:
    parser.error("give a module or --reports")
print(f"reports: {reports}")


def flatten(node, depth, out):
    if isinstance(node, dict):
        msg = node.get("message")
        text = msg.get("text") if isinstance(msg, dict) else None
        if text:
            out.append((depth, text, node.get("status", "")))
        for child in node.get("childrenList", []) or []:
            flatten(child, depth + 1, out)
    elif isinstance(node, list):
        for child in node:
            flatten(child, depth, out)
    return out


def label(path):
    if "rule_not_vacuous_tac" in path:
        if "succeeded" in path:
            return "sanity witness", "the rule is not vacuous. This is not a failure."
        return "sanity failure", "the rule is vacuous."
    if path.endswith("Property satisfied"):
        return "satisfy witness", "the property is reachable. This is not a failure."
    return "counterexample", "the assertion is violated."


traces = []
for f in sorted(glob.glob(str(reports / "treeView/rule_output_*.json"))):
    d = json.loads(Path(f).read_text())
    path = d.get("treeViewPath", "")
    lines = flatten(d.get("callTrace"), 0, [])
    if want in path and lines:
        traces.append((path, lines, *label(path)))
if not any(kind == "counterexample" for _, _, kind, _ in traces) or args.all:
    skipped = 0
else:
    skipped = sum(kind == "sanity witness" for _, _, kind, _ in traces)
    traces = [t for t in traces if t[2] != "sanity witness"]
if not traces:
    hint = f" for {want!r}" if want else ""
    hint2 = " Use --reports to read an older run." if want else ""
    parser.exit(1, f"no counterexample or witness trace{hint} in {reports}.{hint2}\n")
for path, lines, kind, meaning in traces:
    print("=" * 100)
    print(path[:200] if not args.all else path)
    print(f"[{kind}] {meaning}")
    keep = lines if args.all else [l for l in lines if not l[1].startswith("function start: $soroban_sdk") and "from_val" not in l[1]]
    limit = 0 if args.all else args.lines
    dropped = max(len(keep) - limit, 0) if limit else 0
    if dropped:
        print(f"[{dropped} earlier lines dropped. Use --lines 0 or --all to show all.]")
    for depth, text, status in keep[dropped:]:
        print(f"{'  ' * min(depth, 10)}{text if args.all else text[:160]} {status}")
if skipped:
    print(f"[{skipped} sanity witness traces skipped. Use --all to show them.]")
