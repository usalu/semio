"""Proves the replica: it must reproduce the assignments the real engine committed for the existing wfc3d examples."""

import glob
import json
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import dsl
import engine
import problems

ROOT = sys.argv[1]


def graph_doc(data):
    return dict(
        seed=data["seed"],
        tiles=data["tiles"],
        slots=[dict(id=s["id"], pinned=s["pinned"], restricted=s["restricted"]) for s in data["slots"]],
        edges=[dict(from_=None, **{"from": e["from-slot-id"], "to": e["to-slot-id"], "relation": e["relation"]}) for e in data["edges"]],
        rules=[dict(tile_a=r["tile-a-id"], tile_b=r["tile-b-id"], relation=r["relation"], allowed=r["allowed"]) for r in data["rules"]],
    )


for directory in sorted(glob.glob(os.path.join(ROOT, "*", "🧪️tests"))):
    example = os.path.dirname(directory)
    fixture = os.path.join(directory, "🧫️fixtures", "🧩️example", "🔣️.json")
    assets = glob.glob(os.path.join(example, "🖼️assets", "*", "🗣️.dsl.semio"))
    if not os.path.exists(fixture) or not assets:
        continue
    doc = graph_doc(dsl.read(assets[0]))
    problem, slots, tiles = problems.graph_problem(doc, "wfc3d")
    assignment, backtracks = engine.solve(seed=doc["seed"], **problem)
    got = {s: tiles[p] for s, p in zip(slots, assignment)}
    want = json.load(open(fixture))["assignments"]
    print(os.path.basename(example), "MATCH" if got == want else f"DIFF {got} {want}", "backtracks", backtracks)
