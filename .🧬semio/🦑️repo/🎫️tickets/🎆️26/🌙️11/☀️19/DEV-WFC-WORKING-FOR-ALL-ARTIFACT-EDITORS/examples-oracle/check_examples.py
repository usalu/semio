"""Third-party check of the ten added wfc examples, reading the plugin's example files themselves (standard library only).

Usage: python3 check_examples.py <plugin>/🗿️artifacts [seeds] [schema root]
"""

import base64
import os
import re
import sys
import time

sys.dont_write_bytecode = True
import bitmap
import dsl
import engine
import problems
import rust_tables
import schema_check
from layout import ARTIFACT, FOLDER, SUBSET, examples_dir

ROOT = sys.argv[1]
SEEDS = int(sys.argv[2]) if len(sys.argv) > 2 else 100
SCHEMAS = sys.argv[3] if len(sys.argv) > 3 else ROOT


def folder(kind, example):
    return os.path.join(ROOT, examples_dir(kind), FOLDER[example])


def asset(kind, example):
    return os.path.join(folder(kind, example), "🖼️assets", FOLDER[example], "🗣️.dsl.semio")


def schema(kind, document):
    return schema_check.check(document, os.path.join(SCHEMAS, ARTIFACT[kind], SUBSET, "🧬️schema", "📸️snapshot", "🔣️.json"))


def camel(value):
    if isinstance(value, dict):
        return {re.sub(r"-(\w)", lambda m: m.group(1).upper(), k): camel(v) for k, v in value.items()}
    return [camel(v) for v in value] if isinstance(value, list) else value


SOLVER = dict(heuristic="weighted-entropy", restart=dict(kind="never"), maxAttempts=1)


def load_bitmap(example):
    d = dsl.read(asset("bitmap", example))
    pixels = list(base64.b64decode(d["input-pixels"]))
    width, height = d["input-width"], d["input-height"]
    rows = [pixels[y * width : (y + 1) * width] for y in range(height)]
    rust = os.path.join(folder("bitmap", example), "🦀️.rs")
    keys = re.search(r'pub const KEYS: &str = "(.*)";', rust_tables.source(rust)).group(1)
    assert rows == [[keys.index(c) for c in row] for row in rust_tables.constant(rust, "ROWS")], "asset and Rust sample differ"
    document = dict(schema=d["schema"], seed=d["seed"], solver=SOLVER, input=dict(width=width, height=height, palette=d["palette"], pixels=d["input-pixels"]), output=dict(width=d["output-width"], height=d["output-height"], periodic=d["output-periodic"]),
                    model=dict(patternSize=d["pattern-size"], symmetry=d["symmetry"], periodicInput=d["periodic-input"], **({"ground": d["ground"]} if "ground" in d else {})), pinned=d["pinned"], restricted=d["restricted"])
    problem, patterns = bitmap.problem(rows, d["output-width"], d["output-height"], d["pattern-size"], d["symmetry"], d["periodic-input"], d["output-periodic"], d.get("ground"))
    return d["seed"], problem, document, f"{d['output-width']}x{d['output-height']} pixels, {len(patterns)} patterns"


def load_grid2d(example):
    path = os.path.join(folder("grid2d", example), "🦀️.rs")
    bases = {name + "_BASE": rust_tables.constant(path, name + "_BASE") for name in re.findall(r"^const (\w+)_BASE: Base", rust_tables.source(path), re.M)}
    tiles = sorted(rust_tables.constant(path, "TILES"), key=lambda t: t["id"])
    for t in tiles:
        sockets = bases[t["base"]]["sockets"]
        t["sockets"] = "".join(sockets[(side + 4 - t["turns"]) % 4] for side in range(4))
    rules = [dict(tile_a=a["id"], tile_b=b["id"], direction=direction, allowed=True) for a in tiles for b in tiles for direction, i, j in (("right", 1, 3), ("bottom", 2, 0)) if a["sockets"][i] == b["sockets"][j]]
    width, height = rust_tables.scalar(path, "WIDTH"), rust_tables.scalar(path, "HEIGHT")
    text = rust_tables.source(path)
    pinned = [(int(x), int(y), t) for x, y, t in re.findall(r'WfcPinnedCell2d \{ x: (\d+), y: (\d+), tile_id: "([\w-]+)"\.into\(\) \}', text)]
    restricted = []
    if "restricted: open_border()" in text:
        for y in range(height):
            for x in range(width):
                outward = [side for side, edge in enumerate((y == 0, x + 1 == width, y + 1 == height, x == 0)) if edge]
                if outward:
                    restricted.append((x, y, sorted(t["id"] for t in tiles if all(t["sockets"][s] == "." for s in outward))))
    periodic = "periodic_x: true" in text
    seed = rust_tables.scalar(path, "SEED")
    document = dict(tiles=tiles, rules=rules, width=width, height=height, periodic_x=periodic, periodic_y=periodic, pinned=pinned, restricted=restricted)
    problem, _ = problems.grid2d_problem(document)
    colour = dict(r=1, g=2, b=3, a=255)
    wire = dict(schema="s.wfc.grid2d", seed=seed, solver=SOLVER, width=width, height=height, cellWidth=32.0, cellHeight=32.0, periodicX=periodic, periodicY=periodic,
                tiles=[dict(id=t["id"], label=t["label"], weight=t["weight"], media=dict(kind="vector", paths=[dict(segments=[dict(kind="moveTo", to=dict(x=0.0, y=0.0))], fill=colour, strokeWidth=0.0)])) for t in tiles],
                rules=[dict(id=f"rule-{r['direction']}-{r['tile_a']}-{r['tile_b']}", tileAId=r["tile_a"], tileBId=r["tile_b"], direction=r["direction"].upper(), allowed=True) for r in rules],
                pinned=[dict(x=x, y=y, tileId=t) for x, y, t in pinned], masked=[], restricted=[dict(x=x, y=y, tileIds=n) for x, y, n in restricted])
    return seed, problem, wire, f"{width}x{height} cells, {len(tiles)} tiles, {len(rules)} rules"


def load_wfc2d(example):
    path = os.path.join(folder("wfc2d", example), "🦀️.rs")
    tiles = rust_tables.constant(path, "TILES")
    denied = rust_tables.constant(path, "DENIED")
    radius = rust_tables.scalar(path, "RADIUS")
    water = rust_tables.constant(path, "WATER")
    seed = rust_tables.scalar(path, "SEED")
    cells = [(q, r) for r in range(-radius, radius + 1) for q in range(-radius, radius + 1) if abs(q + r) <= radius]
    ring = lambda c: max(abs(c[0]), abs(c[1]), abs(c[0] + c[1]))
    name = lambda c: f"hex-{c[1] + radius}-{c[0] + radius}"
    slots = sorted((dict(id=name(c), pinned="peak" if ring(c) == 0 else None, restricted=water if ring(c) == radius else []) for c in cells), key=lambda s: s["id"])
    edges = sorted((f"edge-{name((q, r))}-{name((q + a, r + b))}", name((q, r)), name((q + a, r + b))) for q, r in cells for a, b in ((1, 0), (0, 1), (-1, 1)) if ring((q + a, r + b)) <= radius)
    rules = sorted((f"rule-{a[0]}-{b[0]}", a[0], b[0]) for i, a in enumerate(tiles) for b in tiles[i:] if abs(a[3] - b[3]) <= 1 and (a[0], b[0]) not in denied)
    document = dict(tiles=[dict(id=t[0], weight=t[2]) for t in tiles], slots=slots, edges=[{"from": a, "to": b, "relation": "coast"} for _, a, b in edges], rules=[dict(tile_a=a, tile_b=b, relation=None, allowed=True) for _, a, b in rules])
    problem, _, _ = problems.graph_problem(document, "wfc2d")
    wire = dict(schema="s.wfc.wfc2d", seed=seed, solver=SOLVER, slots=[dict(id=s["id"], x=0.0, y=0.0, width=2.0, height=2.3, **({"pinnedTileId": s["pinned"]} if s["pinned"] else {}), **({"allowedTileIds": s["restricted"]} if s["restricted"] else {})) for s in slots],
                edges=[dict(id=i, fromSlotId=a, toSlotId=b, relation="coast") for i, a, b in edges], tiles=[dict(id=t[0], label=t[1], weight=t[2], media=dict(Vector=dict(paths=[]))) for t in tiles],
                rules=[dict(id=i, tileAId=a, tileBId=b, allowed=True) for i, a, b in rules])
    return seed, problem, wire, f"{len(slots)} slots, {len(edges)} edges, {len(tiles)} tiles"


def load_grid3d(example):
    d = dsl.read(asset("grid3d", example))
    rust = rust_tables.constant(os.path.join(folder("grid3d", example), "🦀️.rs"), "TILES")
    held = [(t["id"], t["label"], float(t["weight"]), [t["media"]["color"]["r"], *[t["media"]["color"][k] for k in "gba"]] if "g" in t["media"]["color"] else [t["media"]["color"]["r"][k] if isinstance(t["media"]["color"]["r"], dict) else None for k in "rgba"], [float(v) for v in t["media"]["positions"]], t["media"]["indices"]) for t in d["tiles"]]
    assert [(r[0], r[1], r[2], r[4], r[5]) for r in rust] == [(h[0], h[1], h[2], h[4], h[5]) for h in held], "asset and Rust tiles differ"
    document = dict(tiles=d["tiles"], rules=[dict(tile_a=r["tile-a-id"], tile_b=r["tile-b-id"], direction=r["direction"], allowed=r["allowed"]) for r in d["rules"]], width=d["width"], height=d["height"], depth=d["depth"],
                    pinned=[(p["x"], p["y"], p["z"], p["tile-id"]) for p in d["pinned"]], masked=d["masked"], restricted=[(c["x"], c["y"], c["z"], c["tile-ids"]) for c in d.get("restricted", [])])
    problem, _ = problems.grid3d_problem(document)
    colour = lambda c: dict(r=1, g=1, b=1, a=1)
    wire = dict(schema=d["schema"], seed=d["seed"], solver=SOLVER, width=d["width"], height=d["height"], depth=d["depth"], cellSizesX=d["cell-sizes-x"], cellSizesY=d["cell-sizes-y"], cellSizesZ=d["cell-sizes-z"], periodicX=d["periodic-x"], periodicY=d["periodic-y"], periodicZ=d["periodic-z"],
                tiles=[dict(id=t["id"], label=t["label"], weight=t["weight"], media=dict(kind="mesh", mesh=dict(positions=t["media"]["positions"], indices=t["media"]["indices"], color=colour(t)))) for t in d["tiles"]],
                rules=[dict(id=r["id"], tileAId=r["tile-a-id"], tileBId=r["tile-b-id"], direction=r["direction"].upper(), allowed=r["allowed"]) for r in d["rules"]], pinned=[], masked=[], restricted=camel(d["restricted"]))
    return d["seed"], problem, wire, f"{d['width']}x{d['height']}x{d['depth']} cells, {len(d['tiles'])} tiles, {len(d['rules'])} rules"


def load_wfc3d(example):
    d = dsl.read(asset("wfc3d", example))
    slots = [dict(id=s["id"], pinned=s["pinned"], restricted=s["restricted"] or []) for s in d["slots"]]
    document = dict(tiles=d["tiles"], slots=slots, edges=[{"from": e["from-slot-id"], "to": e["to-slot-id"], "relation": e["relation"]} for e in d["edges"]], rules=[dict(tile_a=r["tile-a-id"], tile_b=r["tile-b-id"], relation=r["relation"], allowed=r["allowed"]) for r in d["rules"]])
    problem, names, tiles = problems.graph_problem(document, "wfc3d")
    fixture = os.path.join(folder("wfc3d", example), "🧪️tests", "🧫️fixtures", "🧩️example", "🔣️.json")
    result, _ = engine.solve(seed=d["seed"], **problem)
    import json
    assert json.load(open(fixture, encoding="utf-8"))["assignments"] == {s: tiles[p] for s, p in zip(names, result)}, "committed outcome differs"
    wire = dict(schema=d["schema"], seed=d["seed"], solver=SOLVER, slots=[{k: v for k, v in dict(id=s["id"], x=s["x"], y=s["y"], z=s["z"], width=s["width"], height=s["height"], depth=s["depth"], pinnedTileId=s["pinned"], restrictedTileIds=s["restricted"] or None).items() if v is not None} for s in d["slots"]],
                edges=camel(d["edges"]), tiles=d["tiles"], rules=[{k: v for k, v in camel(r).items() if v is not None} for r in d["rules"]])
    return d["seed"], problem, wire, f"{len(d['slots'])} slots, {len(d['edges'])} edges, {len(d['tiles'])} tiles"


EXAMPLES = [("bitmap", "brick-wall"), ("bitmap", "city-skyline"), ("bitmap", "celtic-knots"), ("grid2d", "circuit-board"), ("grid2d", "castle-plan"), ("grid2d", "rail-tracks"), ("grid3d", "town-houses"), ("grid3d", "rice-terraces"), ("wfc2d", "hex-island"), ("wfc3d", "walled-keep")]
LOAD = dict(bitmap=load_bitmap, grid2d=load_grid2d, wfc2d=load_wfc2d, grid3d=load_grid3d, wfc3d=load_wfc3d)

failed = False
for kind, example in EXAMPLES:
    seed, problem, wire, size = LOAD[kind](example)
    refused = schema(kind, wire)
    solved = clean = worst = 0
    start = time.time()
    for candidate in range(SEEDS):
        result, backtracks = engine.solve(seed=candidate, limit=1000, **problem)
        solved += result is not None
        clean += result is not None and backtracks == 0
        worst = max(worst, backtracks)
    authored, backtracks = engine.solve(seed=seed, limit=1000, **problem)
    failed |= bool(refused) or authored is None or solved * 100 < SEEDS * 95
    print(f"{kind} {example}: {size}; solved {solved}/{SEEDS}, without backtracking {clean}/{SEEDS}, most backtracks {worst}; seed {seed}: {'solved' if authored else 'CONTRADICTION'} after {backtracks} backtracks; {round((time.time() - start) * 1000 / max(SEEDS, 1))} ms per solve in Python; schema {refused or 'ok'}", flush=True)
sys.exit(1 if failed else 0)
