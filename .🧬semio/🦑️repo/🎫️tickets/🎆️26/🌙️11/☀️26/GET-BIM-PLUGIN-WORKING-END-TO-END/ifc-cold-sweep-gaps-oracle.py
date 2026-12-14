import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("ifc-cold-sweep-gaps.vectors.json").read_text())
eps = fixture["epsilon"]


def warm(row):
    start, end = row["from"], row["to"]
    bottom, top = row["height"], row["height"] + row["rise"]
    blocked = sorted((lo, hi) for lo, hi, zlo, zhi in row["cuts"] if zlo < top - eps and zhi > bottom + eps)
    result = []
    for lo, hi in blocked:
        if lo > start + eps:
            result.append((start, min(lo, end)))
        start = max(start, hi)
    if end > start + eps:
        result.append((start, end))
    return [[a, b] for a, b in result if b - a > eps]


def partition(row):
    start, end = row["from"], row["to"]
    bottom, top = row["height"], row["height"] + row["rise"]
    spans = [(max(start, lo), min(end, hi)) for lo, hi, zlo, zhi in row["cuts"] if zlo < top - eps and zhi > bottom + eps and hi > start and lo < end]
    points = sorted({start, end, *(value for span in spans for value in span)})
    gaps = []
    for lo, hi in zip(points, points[1:]):
        if hi <= lo or any(a < hi and b > lo for a, b in spans):
            continue
        if gaps and gaps[-1][1] == lo:
            gaps[-1][1] = hi
        else:
            gaps.append([lo, hi])
    return [gap for gap in gaps if gap[1] - gap[0] > eps]



def scalar_scan(row):
    at, end = row["from"], row["to"]
    bottom, top = row["height"], row["height"] + row["rise"]
    while end > at + eps:
        covered = at
        nearest = end
        for lo, hi, zlo, zhi in row["cuts"]:
            if zlo >= top - eps or zhi <= bottom + eps or hi <= at:
                continue
            if lo <= at + eps:
                covered = max(covered, hi)
            else:
                nearest = min(nearest, lo)
        if covered > at:
            at = covered
            continue
        if nearest - at > eps:
            yield [at, nearest]
        at = nearest


for row in fixture["cases"]:
    assert warm(row) == row["runs"], (row["name"], "warm", warm(row))
    assert partition(row) == row["runs"], (row["name"], "partition", partition(row))
    assert list(scalar_scan(row)) == row["runs"], (row["name"], "scalar scan")
print(f"{len(fixture['cases'])} sweep gap vectors agree")
