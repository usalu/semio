"""Markdown table of the measured volume-rule findings of the plants: python3 summarize.py <label dir> -> stdout. Per plant: findings by rule and scale, for cross-scale the worst IoU, boundary distance p95 and its limit."""
import collections
import json
import re
import sys
from pathlib import Path

K = Path(__file__).resolve().parents[2]
folder = K / "🗑️generated/volume-findings" / sys.argv[1]
rows = []
for f in sorted(folder.glob("*.json")):
    lines = f.read_text(encoding="utf-8").strip().splitlines()
    if not lines:
        continue
    d = json.loads(lines[-1])
    by = collections.Counter()
    worst = None
    for issue in d["issues"]:
        m = re.match(r"VOLUMES (\S+) 1:(\d+) ", issue)
        if not m:
            continue
        by[(m.group(1).replace("volumes-", ""), m.group(2))] += 1
        c = re.search(r"IoU ([\d.]+) \(at least ([\d.]+)\), boundary distance p95 ([\d.]+) mm \(at most ([\d.]+) mm\)", issue)
        if c:
            ratio = float(c.group(3)) / float(c.group(4))
            if worst is None or ratio > worst[0]:
                worst = (ratio, c.group(1), c.group(3), c.group(4))
    kinds = ", ".join(f"{rule} 1:{scale} x{n}" for (rule, scale), n in sorted(by.items()))
    w = f"p95 up to {worst[2]} mm against {worst[3]} mm (x{worst[0]:.2f}), IoU {worst[1]}" if worst else "-"
    rows.append(f"| `{f.stem}` | {d['volumes']} | {kinds or 'none'} | {w} |")
print("| Plant | Findings | Rule, scale, count | Worst cross-scale boundary distance |\n|---|---|---|---|")
print("\n".join(rows))
