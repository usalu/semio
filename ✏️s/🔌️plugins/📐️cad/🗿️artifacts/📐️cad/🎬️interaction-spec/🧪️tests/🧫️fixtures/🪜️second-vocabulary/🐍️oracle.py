"""🐍️ Independent oracle of the second vocabulary step: sheared prisms by the divergence theorem, wires by union-find, rows, falsy values, restarts and commit parameters."""
import cmath
import json
import math
import pathlib


def is_number(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def rise(case):
    part = case["part"]
    (width, depth, height), (x, y, z) = part["extent"], part["origin"]
    lift = part.get("rise")
    lift = 0 if lift is None else lift
    if not is_number(lift) or min(width, depth, height) <= 0:
        return None
    turn = cmath.exp(1j * part.get("yaw", 0))
    corners = []
    for w in (0, height):
        for u, v in ((0, 0), (width, 0), (width, depth), (0, depth)):
            plan = complex(x, y) + complex(u, v) * turn
            corners.append((plan.real, plan.imag, z + w + lift * v / depth))
    faces = ((0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7))
    volume = 0.0
    for a, b, c, d in faces:
        for p, q, r in ((a, b, c), (a, c, d)):
            (ax, ay, az), (bx, by, bz), (cx, cy, cz) = corners[p], corners[q], corners[r]
            volume += (ax * (by * cz - bz * cy) - ay * (bx * cz - bz * cx) + az * (bx * cy - by * cx)) / 6
    return {"cornerHeights": [corner[2] for corner in corners], "volume": volume}


def wires(case, scene):
    if case["selection"] is None:
        return None
    entries = [o for o in scene["objects"] if len(o.get("points", [])) >= 2]
    curves = []
    for entry in entries:
        owner = entry.get("object", entry["id"])
        last = next((c for c in reversed(curves) if c["owner"] == owner), None)
        if last and math.dist(last["points"][-1], entry["points"][0]) <= 1e-6:
            last["ids"].append(entry["id"])
            last["points"] += entry["points"][1:]
        else:
            curves.append({"owner": owner, "ids": [entry["id"]], "points": list(entry["points"])})
    lines, members = {}, {}
    for picked in (s if isinstance(s, str) else s["id"] for s in case["selection"]):
        curve = next((c for c in curves if picked in c["ids"]), None)
        if curve and curve["ids"] not in members.values():
            lines[picked], members[picked] = curve["points"], curve["ids"]
    chosen = list(lines)
    ends = [(c, side, lines[c][side]) for c in chosen for side in (0, -1)]
    node = {(c, side): next((c2, s2) for c2, s2, q in ends if math.dist(p, q) <= 1e-6) for c, side, p in ends}
    parent = {c: c for c in chosen}

    def root(c):
        while parent[c] != c:
            c = parent[c]
        return c

    for a in chosen:
        for b in chosen:
            if {node[a, 0], node[a, -1]} & {node[b, 0], node[b, -1]}:
                parent[root(b)] = root(a)
    out = []
    for key in dict.fromkeys(root(c) for c in chosen):
        group = [c for c in chosen if root(c) == key]
        uses = [node[c, side] for c in group for side in (0, -1)]
        wire = {"id": group[0], "edges": [e for c in group for e in members[c]], "closed": all(uses.count(n) == 2 for n in uses), "length": math.fsum(math.dist(a, b) for c in group for a, b in zip(lines[c], lines[c][1:])), "start": None, "end": None}
        if max(uses.count(n) for n in uses) <= 2:
            loose = [node[c, side] for c in group for side in (0, -1) if uses.count(node[c, side]) == 1]
            here = first = loose[0] if loose else node[group[0], 0]
            walked, segments = [], []
            while len(walked) < len(group):
                edge = next(c for c in group if c not in walked and here in (node[c, 0], node[c, -1]))
                walked.append(edge)
                segments += members[edge] if node[edge, 0] == here else members[edge][::-1]
                here = node[edge, -1] if node[edge, 0] == here else node[edge, 0]
            wire.update(edges=segments, start=lines[first[0]][first[1]], end=lines[here[0]][here[1]])
        out.append(wire)
    return out


def evaluate(expr, context):
    kind = expr["kind"]
    if kind == "const":
        return expr["value"]
    if kind == "path":
        value = context
        for segment in expr["segments"]:
            value = value.get(segment["name"]) if isinstance(value, dict) else None
        return value
    if kind == "exists":
        return evaluate({**expr["target"], "kind": "path"}, context) is not None
    if kind == "if":
        value = evaluate(expr["condition"], context)
        return evaluate(expr["then" if value not in (None, False, 0, "", [], {}) else "else"], context)
    if kind == "binop":
        same = evaluate(expr["left"], context) == evaluate(expr["right"], context)
        return same if expr["operation"] == "==" else not same
    if kind == "call" and expr["function"] == "field":
        record, name = (evaluate(a, context) for a in expr["args"])
        return record.get(name) if isinstance(record, dict) and isinstance(name, str) else None
    raise KeyError(kind)


def when(case):
    holds = {None} | {g["name"] for g in case["guards"] if evaluate(g["expr"], case["context"])}
    offered = [row["event"] for row in case["rows"] if row["state"] == case["state"] and row.get("when") in holds]
    return {"offered": offered, "bare": next(iter(offered), None)}


def repeat(case):
    spec = case["spec"]
    initial = next(s for s in spec["machine"]["states"] if s["name"] == spec["machine"]["initial"])
    started = {e["target"]["segments"][0]["name"]: evaluate(e["value"], {}) for h in initial["on"] if h["event"] == "start" for t in h["transitions"] for e in t["effects"]}
    carried = {k: case["context"][k] for k in spec["commit"].get("carry", []) if case["context"].get(k) is not None}
    return {"state": initial["name"], "context": {**started, **carried}}


def commit(case, scene):
    action, params = case["action"], case["params"]
    table = {
        "transform.copy": "targets:ids from:point to:point count:count spacing:point?", "transform.rotate": "targets:ids center:point angle:number keepOriginal:flag",
        "transform.mirror": "targets:ids start:point end:point keepOriginal:flag", "transform.scale1d": "targets:ids origin:point axis:unit factor:positive",
        "transform.scale3d": "targets:ids origin:point factor:positive", "feature.offsetFaces": "faceIds:ids distance:number bothSides:flag",
        "feature.extrudeWireToSolid": "wireId:id direction:unit distance:number bothSides:flag", "curve.controlPoint": "points:points degree:degree closed:flag",
        "curve.interpolate": "points:points closed:flag", "surface.loft": "sections:wires2 closed:flag ruled:flag",
        "surface.sweep1": "rail:wire sections:wires1", "surface.sweep2": "railA:wire railB:wire sections:wires1", "surface.network": "curves:wires4",
    }
    vector = lambda v: isinstance(v, list) and len(v) == 3 and all(map(is_number, v))
    holds = {
        "ids": lambda v: isinstance(v, list) and bool(v) and all(isinstance(i, str) for i in v), "id": lambda v: isinstance(v, str) and bool(v),
        "point": vector, "unit": lambda v: vector(v) and math.isclose(math.hypot(*v), 1, abs_tol=1e-6), "number": is_number,
        "positive": lambda v: is_number(v) and v > 0, "flag": lambda v: v is True or v is False, "count": lambda v: is_number(v) and v in range(1, 257),
        "degree": lambda v: is_number(v) and v in range(1, 6), "points": lambda v: isinstance(v, list) and len(v) >= 2 and all(map(vector, v)),
        "wire": lambda v: isinstance(v, dict) and "id" in v,
        **{f"wires{n}": lambda v, n=n: isinstance(v, list) and len(v) >= n and all(isinstance(s, dict) and "id" in s for s in v) for n in (1, 2, 4)},
    }
    names = dict(entry.split(":") for entry in table[action].split())
    refused = [name for name in params if name not in names]
    for name, kind in names.items():
        if name not in params:
            if not kind.endswith("?"):
                refused.append(name)
        elif not holds[kind.rstrip("?")](params[name]):
            refused.append(name)
    if action.startswith("curve.") and not refused and len(params["points"]) < max(params.get("degree", 1) + 1, 3 if params["closed"] else 2):
        refused.append("points")
    if action == "transform.mirror" and "start" not in refused and params["start"][:2] == params["end"][:2]:
        refused.append("start")
    if refused:
        return {"resolved": {}, "refused": refused}
    resolved = dict(params)
    for name, kind in names.items():
        if kind.startswith("wire") and kind != "wireId":
            resolved[name] = params[name]["id"] if kind == "wire" else [record["id"] for record in params[name]]
    if action == "transform.copy":
        spacing = params.get("spacing") or [b - a for a, b in zip(params["from"], params["to"])]
        resolved["offsets"] = [[component * step for component in spacing] for step in range(1, params["count"] + 1)]
    elif action.startswith("transform."):
        moved = {}
        for target in params["targets"]:
            for obj in (o for o in scene["objects"] if o["id"] == target):
                moved[target] = [transform(action, params, point) for point in vertices(obj)]
        if moved:
            resolved["moved"] = moved
    return {"resolved": resolved, "refused": []}


def vertices(obj):
    if "points" in obj:
        return obj["points"]
    (x, y, z), (width, depth, height) = obj["origin"], obj["extent"]
    return [[x + u, y + v, z + w] for w in (0, height) for u, v in ((0, 0), (width, 0), (width, depth), (0, depth))]


def transform(action, params, point):
    x, y, z = point
    if action == "transform.rotate":
        cx, cy = params["center"][:2]
        turned = complex(cx, cy) + (complex(x, y) - complex(cx, cy)) * cmath.exp(1j * params["angle"])
        return [turned.real, turned.imag, z]
    if action == "transform.mirror":
        start, end = complex(*params["start"][:2]), complex(*params["end"][:2])
        line = (end - start) / abs(end - start)
        image = start + line * ((complex(x, y) - start) / line).conjugate()
        return [image.real, image.imag, z]
    origin = params["origin"]
    if action == "transform.scale3d":
        return [o + (p - o) * params["factor"] for p, o in zip(point, origin)]
    axis = params["axis"]
    along = math.fsum((p - o) * a for p, o, a in zip(point, origin, axis))
    return [p + a * along * (params["factor"] - 1) for p, a in zip(point, axis)]


def repeats(case):
    repeat = case["repeat"]
    return repeat if isinstance(repeat, bool) else evaluate(repeat, case["context"]) not in (None, False, 0, "", [], {})


def keys(case):
    broken = []
    for state in case["states"]:
        offered = [(t["key"], h["event"]) for h in state["on"] for t in h["transitions"]]
        if any(k in "0123456789-.," for k, _ in offered) or len(set(offered)) != len({k for k, _ in offered}):
            broken.append(state["name"])
    return broken


def close(a, b):
    if isinstance(a, dict):
        return isinstance(b, dict) and a.keys() == b.keys() and all(close(v, b[k]) for k, v in a.items())
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(map(close, a, b))
    if is_number(a):
        return is_number(b) and math.isclose(a, b, rel_tol=1e-9, abs_tol=1e-9)
    return type(a) is type(b) and a == b


fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf8"))
RECOMPUTE = {"rise": rise, "wires": lambda case: wires(case, fixture["scene"]), "when": when, "expression": lambda case: evaluate(case["expr"], case["context"]), "repeat": repeat, "commit": lambda case: commit(case, fixture["scene"]), "keys": keys, "repeats": repeats}
bad = [case["name"] for case in fixture["cases"] if not close(case["expect"], RECOMPUTE[case["kind"]](case))]
print(f"{len(fixture['cases']) - len(bad)}/{len(fixture['cases'])} cases agree" + "".join(f"\n  {name}" for name in bad))
raise SystemExit(1 if bad else 0)
