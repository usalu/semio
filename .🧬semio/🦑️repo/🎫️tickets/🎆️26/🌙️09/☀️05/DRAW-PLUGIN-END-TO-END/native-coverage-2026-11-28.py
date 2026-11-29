#!/usr/bin/env python3
"""🧮️ Per-law coverage of one targeted step: every named filter must match at least one executed test, else it is reported as NOT RUN, never green. Usage: native-coverage-2026-11-28.py <step title> <log-glob-label> <filter>..."""
import glob, os, re, sys, time
T = os.path.dirname(os.path.abspath(__file__))
G = os.path.join(T, "🗑️generated")
title, label, filters = sys.argv[1], sys.argv[2], sys.argv[3:]
text = ""
for f in sorted(glob.glob(os.path.join(G, f"g28-{label}-a*.txt"))): text += open(f, errors="replace").read()
started = re.findall(r"^test (\S+) \.\.\.", text, re.M)
failed_names = set()
for block in re.findall(r"^failures:\n((?:    \S+\n)+)", text, re.M): failed_names.update(l.strip() for l in block.splitlines())
ignored_names = set(re.findall(r"^test (\S+) \.\.\. ignored", text, re.M))
ran = [(n, "FAILED" if n in failed_names else ("ignored" if n in ignored_names else "ok")) for n in dict.fromkeys(started)]
lines = [f"\n#### Per-law coverage: {title} ({time.strftime('%F %H:%M')})\n", "| filter | tests matched | verdict |", "| --- | --- | --- |"]
for f in filters:
    hit = [(n, r) for n, r in ran if f in n]
    if not hit: verdict = "NOT RUN (0 tests matched)"
    elif any(r == "FAILED" for _, r in hit): verdict = "FAILED: " + ", ".join(n for n, r in hit if r == "FAILED")[:300]
    elif all(r == "ignored" for _, r in hit): verdict = "NOT RUN (ignored)"
    else: verdict = "green"
    lines.append(f"| `{f}` | {len(hit)} | {verdict} |")
open(os.path.join(T, "draw-native-tests-2026-11-28.md"), "a").write("\n".join(lines) + "\n")
