"""📊️ Mean wrong area per asset, pose and view (all drawings and scales) of several outputs of `area.ts`: `python3 compare.py <file…>`."""
import collections, pathlib, sys

tables = []
for name in sys.argv[1:]:
    table = collections.defaultdict(list)
    for line in pathlib.Path(name).read_text().splitlines():
        key, values = line.split(": ", 1)
        slug, _, _, pose = key.split(" ")
        for part in values.split(" | "):
            view, value = part.split()
            table[(slug, pose, view)].append(float(value))
    tables.append(table)
for key in tables[0]:
    print(*key, *(f"{sum(t[key]) / len(t[key]):.1f}" for t in tables))
