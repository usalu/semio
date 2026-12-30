#!/usr/bin/python3 -I
"""🔀️ Three-way route per missing file (base lossy, ours today, theirs good) and its place in the g1-m01 burst list."""
import collections, json, os, re, subprocess, sys

OUT, BURST = sys.argv[1], sys.argv[2]
rows = [row for row in json.load(open(f"{OUT}/today.json")) if row["missing"] >= 3 or row["lost"]]
burst = []
for line in open(BURST, encoding="utf-8"):
    cells = [cell.strip().strip("`") for cell in line.strip().strip("|").split("|")]
    if len(cells) == 7 and re.fullmatch(r"[0-9a-f]{8}", cells[2]): burst.append(cells)
os.makedirs(f"{OUT}/merge", exist_ok=True)

def blob(name): return subprocess.run(["git", "cat-file", "blob", name], stdout=subprocess.PIPE, check=True).stdout

for row in rows:
    match = [cells for cells in burst if row["path"].endswith(cells[1])]
    exact = [cells for cells in match if row["lossy"] and row["lossy"].startswith(cells[3])]
    row["burst"] = "m01 wrote these bytes" if exact else "m01 listed" if match else ""
    if not row["lossy"]: row["route"] = "take the good blob (file absent)" if not row["exists"] else "exists again"; continue
    for label, data in (("ours", open(row["path"], "rb").read() if row["exists"] else b""), ("base", blob(row["lossy"])), ("theirs", blob(row["good"]))):
        open(f"{OUT}/merge/{label}", "wb").write(data)
    merged = subprocess.run(["git", "merge-file", "-p", f"{OUT}/merge/ours", f"{OUT}/merge/base", f"{OUT}/merge/theirs"], stdout=subprocess.PIPE)
    row["route"] = "absent today" if not row["exists"] else "clean" if merged.returncode == 0 else f"{merged.returncode} conflicts"
json.dump(rows, open(f"{OUT}/route.json", "w"), ensure_ascii=False, indent=1)
for area in ("production", "config", "test"):
    chosen = [row for row in rows if row["area"] == area]
    print(area, len(chosen), dict(collections.Counter(row["burst"] or "not in burst list" for row in chosen)), dict(collections.Counter("clean" if row["route"] == "clean" else "conflict" if "conflicts" in row["route"] else row["route"] for row in chosen)))
