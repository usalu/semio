"""🐍️ Independent Python model of the divergence report: reads {rows, classes} (or {batch: [rows, ...], classes}, answered as a list) on stdin (a row is a unit-cache lookup with `crate`, `outcome`, `components`, optional `values`) and writes {crates, variants, extra, classes: [{name, collapsed}], closed, floor} (closed: the classes that have rules are equal, floor: all are). Variants are counted per (crate, target) as the number of distinct component sets after the ignored components and the masked class are removed."""
import json
import sys
from collections import defaultdict


def count(groups, drop):
    total = 0
    for rows in groups.values():
        seen = set()
        for row in rows:
            seen.add(frozenset((n, h) for n, h in row["components"].items() if n not in drop and n != "roots" and n != "env:CARGO_MANIFEST_DIR" and not n.startswith("extern:") and not n.startswith("env:CARGO_PKG")))
        total += len(seen)
    return total


def run(request):
    groups = defaultdict(list)
    for row in request["rows"]:
        if row["outcome"] == "miss":
            groups[(row["crate"], (row.get("values") or {}).get("args.target", "host"))].append(row)
    everything = count(groups, set())
    classes = [{"name": c["name"], "collapsed": everything - count(groups, set(c["components"]))} for c in request["classes"]]
    union = {n for c in request["classes"] for n in c["components"]}
    return {"crates": len(groups), "variants": everything, "extra": everything - len(groups), "classes": classes, "closed": count(groups, {n for c in request["classes"] if c["rules"] for n in c["components"]}), "floor": count(groups, union)}


if __name__ == "__main__":
    request = json.load(sys.stdin)
    json.dump([run({"rows": rows, "classes": request["classes"]}) for rows in request["batch"]] if "batch" in request else run(request), sys.stdout)
