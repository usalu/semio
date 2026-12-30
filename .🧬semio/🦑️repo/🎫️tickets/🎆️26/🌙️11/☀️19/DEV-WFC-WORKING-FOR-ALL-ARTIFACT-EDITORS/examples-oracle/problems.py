"""Compiles each artifact's document into the engine replica's problem exactly as the plugin's inference jobs do (standard library only)."""

import base64

import engine


def graph_problem(doc, allowed_of):
    tiles = [t["id"] for t in doc["tiles"]]
    index = {t: i for i, t in enumerate(tiles)}
    weights = [t["weight"] if t["weight"] > 0 else 1.0 for t in doc["tiles"]]
    relations = []
    for edge in doc["edges"]:
        if edge["relation"] not in relations:
            relations.append(edge["relation"])
    if allowed_of == "wfc2d":
        relations.sort()
    allow = [[0] * len(tiles) for _ in relations]
    deny = [[0] * len(tiles) for _ in relations]
    for rule in doc["rules"]:
        a, b = index[rule["tile_a"]], index[rule["tile_b"]]
        for r, name in enumerate(relations):
            if rule["relation"] is None or rule["relation"] == name:
                table = allow if rule["allowed"] else deny
                table[r][a] |= 1 << b
                table[r][b] |= 1 << a
    for r in range(len(relations)):
        allow[r] = [x & ~y for x, y in zip(allow[r], deny[r])]
    nodes = {s["id"]: i for i, s in enumerate(doc["slots"])}
    arcs = [[] for _ in doc["slots"]]
    for edge in doc["edges"]:
        a, b, r = nodes[edge["from"]], nodes[edge["to"]], relations.index(edge["relation"])
        arcs[a].append((b, r))
        arcs[b].append((a, r))
    for row in arcs:
        row.sort()
    fixed = {i: index[s["pinned"]] for i, s in enumerate(doc["slots"]) if s.get("pinned")}
    domains = None
    if any(s.get("restricted") for s in doc["slots"]):
        domains = [sum(1 << index[t] for t in s["restricted"]) if s.get("restricted") else (1 << len(tiles)) - 1 for s in doc["slots"]]
    return dict(weights=weights, allowed=allow, arcs=arcs, fixed=fixed, domains=domains), [s["id"] for s in doc["slots"]], tiles


def grid_arcs(width, height, periodic_x, periodic_y, masked=()):
    arcs = []
    for y in range(height):
        for x in range(width):
            row = []
            if (x, y) not in masked:
                for r, (dx, dy) in enumerate(((1, 0), (-1, 0), (0, 1), (0, -1))):
                    nx, ny = x + dx, y + dy
                    if periodic_x:
                        nx %= width
                    if periodic_y:
                        ny %= height
                    if 0 <= nx < width and 0 <= ny < height and (nx, ny) not in masked:
                        row.append((ny * width + nx, r))
            arcs.append(row)
    return arcs


def grid2d_problem(doc):
    tiles = [t["id"] for t in doc["tiles"]]
    index = {t: i for i, t in enumerate(tiles)}
    allow = [[0] * len(tiles) for _ in range(4)]
    inverse = (1, 0, 3, 2)
    for rule in doc["rules"]:
        r = {"right": 0, "left": 1, "bottom": 2, "top": 3}[rule["direction"]]
        a, b = index[rule["tile_a"]], index[rule["tile_b"]]
        if rule["allowed"]:
            allow[r][a] |= 1 << b
            allow[inverse[r]][b] |= 1 << a
    width, height = doc["width"], doc["height"]
    masked = set(doc.get("masked", ()))
    fixed = {y * width + x: index[t] for x, y, t in doc.get("pinned", ()) if (x, y) not in masked}
    for x, y in masked:
        fixed[y * width + x] = 0
    domains = None
    if doc.get("restricted"):
        domains = [(1 << len(tiles)) - 1] * (width * height)
        for x, y, names in doc["restricted"]:
            domains[y * width + x] = sum(1 << index[t] for t in set(names))
    weights = [t["weight"] for t in doc["tiles"]]
    return dict(weights=weights, allowed=allow, arcs=grid_arcs(width, height, doc.get("periodic_x", False), doc.get("periodic_y", False), masked), fixed=fixed, domains=domains), tiles


OFFSETS3 = ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))
DIRECTIONS3 = {"right": 0, "left": 1, "top": 2, "bottom": 3, "back": 4, "front": 5}

def grid3d_problem(doc):
    tiles = [t["id"] for t in doc["tiles"]]
    index = {t: i for i, t in enumerate(tiles)}
    allow = [[0] * len(tiles) for _ in range(6)]
    deny = [[0] * len(tiles) for _ in range(6)]
    for rule in doc["rules"]:
        r = DIRECTIONS3[rule["direction"]]
        a, b = index[rule["tile_a"]], index[rule["tile_b"]]
        table = allow if rule["allowed"] else deny
        table[r][a] |= 1 << b
        table[r ^ 1][b] |= 1 << a
    for r in range(6):
        allow[r] = [x & ~y for x, y in zip(allow[r], deny[r])]
    width, height, depth = doc["width"], doc["height"], doc["depth"]
    assert not doc.get("masked"), "the replica covers unmasked 3D grids"
    arcs = []
    for z in range(depth):
        for y in range(height):
            for x in range(width):
                row = []
                for r, (dx, dy, dz) in enumerate(OFFSETS3):
                    nx, ny, nz = x + dx, y + dy, z + dz
                    if 0 <= nx < width and 0 <= ny < height and 0 <= nz < depth:
                        row.append(((nz * height + ny) * width + nx, r))
                arcs.append(row)
    fixed = {(z * height + y) * width + x: index[t] for x, y, z, t in doc.get("pinned", ())}
    weights = [t["weight"] if t["weight"] > 0 else 1.0 for t in doc["tiles"]]
    domains = None
    if doc.get("restricted"):
        domains = [(1 << len(tiles)) - 1] * (width * height * depth)
        for x, y, z, names in doc["restricted"]:
            domains[(z * height + y) * width + x] = sum(1 << index[t] for t in set(names))
    return dict(weights=weights, allowed=allow, arcs=arcs, fixed=fixed, domains=domains), tiles
