from collections import Counter, defaultdict
from fractions import Fraction
import json
import sys


def plan(case):
    entries, blobs, need = case["entries"], case["blobs"], case["need"]
    order = sorted(entries, key=lambda row: (row["access"], row["id"]))
    protected = set()
    for holder, floor in case["floors"].items():
        retained = set()
        for row in sorted(entries, key=lambda row: (-row["access"], row["id"])):
            if sum(blobs[d]["size"] for d in retained) >= floor:
                break
            if row["holder"] == holder and all(d in blobs for d in row["digests"]):
                protected.add(row["id"])
                retained.update(row["digests"])
    forbidden = protected.union(case["pinned"])

    def collect(candidates):
        remaining = {row["id"]: set(row["digests"]) for row in entries}
        chosen = []
        released = set()
        while sum(blobs[d]["size"] for d in released) < need:
            progress = False
            for row in candidates:
                if sum(blobs[d]["size"] for d in released) >= need:
                    break
                name = row["id"]
                if name in forbidden or name not in remaining:
                    continue
                references = Counter(d for digests in remaining.values() for d in digests)
                dead = any(d not in blobs for d in remaining[name])
                free = {d for d in remaining[name] if d in blobs and blobs[d]["freeable"] and references[d] == 1}
                if dead or free:
                    released.update(free)
                    chosen.append(name)
                    del remaining[name]
                    progress = True
            if not progress:
                break
        return dict(entries=chosen, digests=sorted(released),
                    freedBytes=sum(blobs[d]["size"] for d in released), protectedEntries=len(protected))

    slots = defaultdict(list)
    for position, row in enumerate(order):
        if row["id"] in forbidden or not row["rebuildMs"] or row["rebuildMs"] <= 0:
            continue
        digests = set(row["digests"])
        if not digests.issubset(blobs):
            continue
        recoverable = sum(blobs[d]["size"] for d in digests if blobs[d]["freeable"])
        if recoverable:
            bucket = (row["holder"], row["access"] // case["window"])
            slots[bucket].append((position, Fraction(row["rebuildMs"], recoverable)))

    selected = list(order)
    for positions in slots.values():
        for (destination, _), (origin, _) in zip(positions, sorted(positions, key=lambda item: item[::-1])):
            selected[destination] = order[origin]
    result = collect(selected)
    return result if result["freedBytes"] >= need else collect(order)


print(json.dumps([plan(case) for case in json.load(sys.stdin)["cases"]]))
