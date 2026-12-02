"""🧾 Turns the output of `look.ts --check true` (one or more assets, the four scales) into the per-asset table of a chunk report.

Usage: python3 b-report.py <check.txt> prints markdown rows `asset | scale | shapes e/f/p | solids | 3D envelope rest x/y/z | 2D envelope e/f/p | silhouette e/f/p | validators`.
"""
import re
import sys

rows, row = [], None
for line in open(sys.argv[1], encoding="utf8"):
    head = re.match(r"== (\S+) / goofy / 1:(\d+) / (\S+) ==", line)
    if head:
        row = {"asset": head[1], "scale": head[2], "pose": head[3], "e2": [], "sil": []}
        rows.append(row)
    elif line.startswith("validators"):
        row["ok"] = line.split(":", 1)[1].strip()
    elif line.startswith("counts"):
        m = re.search(r"elevation (\d+), front (\d+), plan (\d+) \| solids (\d+)", line)
        row["shapes"], row["solids"] = ("%s / %s / %s" % (m[1], m[2], m[3]), m[4]) if m else ("body only", re.search(r"solids (\d+)", line)[1])
    elif line.startswith("3D envelope rest"):
        row["rest"] = " / ".join(re.findall(r"\) ([\d.]+) %", line))
    elif re.match(r"(elevation|front|plan):", line):
        m = re.search(r"2D envelope ([\d.]+) % \| 3D vs 2D silhouette ([\d.]+) %", line)
        row["e2"].append(m[1])
        row["sil"].append(m[2])
print("| Asset | Scale | Shapes e / f / p | Solids | 3D envelope at rest x / y / z (%) | 2D envelope e / f / p (%) | Silhouette 3D vs 2D e / f / p (%) | Validators |")
print("|---|---|---|---|---|---|---|---|")
for r in rows:
    print("| %s | 1:%s | %s | %s | %s | %s | %s | %s |" % (r["asset"], r["scale"], r["shapes"], r["solids"], r["rest"], " / ".join(r["e2"]) or "no drawing", " / ".join(r["sil"]) or "no drawing", r["ok"]))
