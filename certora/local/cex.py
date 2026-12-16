#!/usr/bin/env python3
"""Print the call trace of each rule_output in the latest local run of a module.

usage: cex.py <module> [rule_substring] [--all]
Reads certora_out/<module>, which certora/local/prove.sh writes. Runs on the host or in the image.
"""
import glob
import json
import sys
from pathlib import Path

PROJECT = Path(__file__).resolve().parents[2]
module = sys.argv[1]
want = next((a for a in sys.argv[2:] if not a.startswith("--")), "")
show_all = "--all" in sys.argv
reports = sorted((PROJECT / "certora_out" / module).glob("emv-*/Reports"), key=lambda p: p.stat().st_mtime)[-1]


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


for f in sorted(glob.glob(str(reports / "treeView/rule_output_*.json"))):
    d = json.loads(Path(f).read_text())
    path = d.get("treeViewPath", "")
    if want not in path:
        continue
    print("=" * 100)
    print(path[:200])
    lines = flatten(d.get("callTrace"), 0, [])
    keep = lines if show_all else [l for l in lines if not l[1].startswith("function start: $soroban_sdk") and "from_val" not in l[1]]
    for depth, text, status in keep[-60:]:
        print(f"{'  ' * min(depth, 10)}{text[:160]} {status}")
