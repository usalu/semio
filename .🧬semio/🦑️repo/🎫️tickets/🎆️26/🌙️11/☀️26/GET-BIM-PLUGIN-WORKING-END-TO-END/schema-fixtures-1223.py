"""🧫️ Writes the language-neutral fixtures of schema-design-1223.md. Expected values are computed here with the standard library only, independently of any implementation. Run: python3 -I schema-fixtures-1223.py"""
import json
import math
import pathlib

OUT = pathlib.Path(__file__).resolve().parent / "schema-fixtures-1223"


def r(v):
    return round(v, 9) + 0.0


def pt(x, y):
    return {"x": r(x), "y": r(y)}


def line(a, b):
    return {"Line": {"start": pt(*a), "end": pt(*b)}}


def vtx(x, y, bulge=0.0):
    return {"x": x, "y": y, "bulge": bulge}


def rect(x0, y0, x1, y1):
    return [vtx(x0, y0), vtx(x1, y0), vtx(x1, y1), vtx(x0, y1)]


def shoelace(ring):
    return abs(sum(a["x"] * b["y"] - b["x"] * a["y"] for a, b in zip(ring, ring[1:] + ring[:1]))) / 2


def wall(start, end, bulge=None, name="Wall"):
    axis = line(start, end) if bulge is None else {"Arc": {"start": pt(*start), "end": pt(*end), "bulge": bulge}}
    return {"storey": "s0", "wall_type": "wt1", "axis": axis, "location": "Center", "base_offset": 0.0, "top": {"Unconnected": {"height": 3.0}}, "phase": "New", "name": name}


BASE = {
    "sites": {"site": {"name": "Site", "latitude": 47.0, "longitude": 8.0, "elevation": 0.0, "true_north": 0.0, "boundary": []}},
    "buildings": {"b1": {"site": "site", "name": "House", "origin": pt(0, 0), "rotation": 0.0, "elevation": 0.0}},
    "storeys": {"s0": {"building": "b1", "name": "Ground", "level": 0, "height": 3.0}},
}


def step(mutation, payload, outcome="applied", diff=None, inverse=None, code=None):
    row = {"mutation": mutation, "payload": payload, "outcome": outcome}
    if code:
        row["code"] = code
    if diff is not None:
        row["diff"] = diff
    if inverse is not None:
        row["inverse"] = inverse
    return row


def inv(mutation, **payload):
    return {"mutation": mutation, "payload": payload}


def emit(name, item, model, steps, inference):
    OUT.mkdir(exist_ok=True)
    body = {"item": item, "input": {**BASE, **model}, "steps": steps, "inference": inference}
    (OUT / f"{name}.json").write_text(json.dumps(body, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")


def creating(collection, mutation, delete, ident, record):
    return step(mutation, {"id": ident, {"scope_boxes": "scope_box"}.get(collection, collection[:-1]): record}, diff={collection: {ident: {"Created": record}}}, inverse=[inv(delete, id=ident)])


ASSIGNED = {"SetView": ("cut_height", "top", "bottom", "crop", "phase", "template", "section_box", "scope_box", "callout"), "SetKeynote": ("parent",)}
GRAPHIC = ("hidden", "halftone", "line_weight", "line_style", "colour", "pattern")
ASSIGNED.update({"SetViewport": ("crop", "label", "table", "detail_number"), "SetSite": ("georeference",), "SetMaterial": ("cut_hatch", "surface_hatch"), "SetElementOverride": GRAPHIC, "SetViewCategoryOverride": GRAPHIC, "SetTemplateCategoryOverride": GRAPHIC, "SetViewFilterOverride": GRAPHIC + ("order",), "SetTemplateFilterOverride": GRAPHIC + ("order",)})
PATCHED = {"views": "SetView", "viewports": "SetViewport", "sites": "SetSite", "materials": "SetMaterial", "element_overrides": "SetElementOverride", "category_overrides": "SetViewCategoryOverride", "filter_overrides": "SetViewFilterOverride"}


def wired(value):
    """🔌️ The wire spelling of a snapshot value: a vertex is `{point, bulge}`."""
    if isinstance(value, list):
        return [wired(v) for v in value]
    if not isinstance(value, dict):
        return value
    if set(value) == {"x", "y", "bulge"}:
        return {"point": {"x": value["x"], "y": value["y"]}, "bulge": value["bulge"]}
    return {k: wired(v) for k, v in value.items()}


def operation(row):
    """🔌️ The wire spelling of a mutation: `mutation` in camelCase beside its fields, assigned fields as `{"value": …}`."""
    name, payload = row["mutation"], wired(row["payload"])
    fields = {k: {"value": v} if k in ASSIGNED.get(name, ()) else v for k, v in payload.items()}
    return {"mutation": name[0].lower() + name[1:], **fields}


def delta(collection, entry):
    """🔌️ The wire spelling of a diff entry: `{entry, value}`."""
    if entry == "Deleted":
        return {"entry": "Deleted"}
    ((kind, value),) = entry.items()
    value = wired(value)
    if kind == "Patched" and collection in PATCHED:
        value = {k: {"value": v} if k in ASSIGNED[PATCHED[collection]] else v for k, v in value.items()}
    return {"entry": kind, "value": value}


def stepped(row):
    """🔌️ The wire spelling of one step: the operation, its keyed diff (the project patch is not keyed) and its inverse operations."""
    out = {"mutation": operation(row), "outcome": row["outcome"]}
    if "code" in row:
        out["code"] = row["code"]
    if "diff" in row:
        out["diff"] = {c: wired(rows) if c == "project" else {i: delta(c, e) for i, e in rows.items()} for c, rows in row["diff"].items()}
    if "inverse" in row:
        out["inverse"] = [operation(r_) for r_ in row["inverse"]]
    return out


def emit_wire(name, item, model, steps, inference):
    """🧫️ A fixture in the notation the codecs read."""
    emit(name, item, wired(model), [stepped(row) for row in steps], inference)


def material(name, category):
    return {"name": name, "category": category, "color": {"r": 0.6, "g": 0.6, "b": 0.6}, "density": 2000.0, "conductivity": 1.5, "specific_heat": 900.0}


def pins():
    w = {"walls": {"w1": wall((0, 0), (4, 0))}}
    emit_wire("02-pins", 2, w, [
        step("PinElements", {"ids": ["w1"], "reason": "surveyed"}, diff={"pins": {"w1": {"Created": {"reason": "surveyed"}}}}, inverse=[inv("UnpinElements", ids=["w1"])]),
        step("MoveElements", {"ids": ["w1"], "vector": pt(1, 0)}, "rejected", code="Invariant"),
        step("DeleteElements", {"ids": ["w1"]}, "rejected", code="Invariant"),
        step("PinElements", {"ids": ["w1"], "reason": "surveyed"}, "no-op", code="NoOp"),
        step("UnpinElements", {"ids": ["w1"]}, diff={"pins": {"w1": "Deleted"}}, inverse=[inv("PinElements", ids=["w1"], reason="surveyed")]),
    ], {"pinned_after": []})


def dimensions():
    chord, bulge = 4.0, 0.5
    radius = chord * (1 + bulge * bulge) / (4 * abs(bulge))
    sagitta = bulge * chord / 2
    centre = pt(10 + chord / 2, radius - sagitta)
    model = {
        "walls": {"w1": wall((0, 0), (4, 0)), "w2": wall((0, 0), (0, 3)), "w3": wall((10, 0), (14, 0), bulge)},
        "annotation_styles": {"std": {"name": "Standard", "text_height": 2.5, "terminator": "Arrow", "unit": "Metre", "precision": 2, "mark_size": 1.5, "gap": 1.0, "overshoot": 2.0}},
        "slabs": {"f1": {"storey": "s0", "slab_type": "st1", "boundary": rect(0, 0, 8, 6), "holes": [], "offset": -0.05, "phase": "New", "name": "Floor"}},
        "terrains": {"t1": {"site": "site", "name": "Ground", "points": [{"x": 20.0, "y": 0.0, "z": 0.0}, {"x": 30.0, "y": 0.0, "z": 1.0}, {"x": 30.0, "y": 10.0, "z": 1.0}, {"x": 20.0, "y": 10.0, "z": 0.0}], "boundary": [], "material": "soil", "contour_interval": 0.5}},
    }
    on = {"Storey": {"storey": "s0"}}
    face = lambda w: {"WallAxis": {"wall": w}}
    angular = {"on": on, "kind": "Angular", "anchors": [face("w1"), face("w2")], "angle": r(math.pi / 4), "offset": 1.5, "style": "std", "name": "A"}
    radial = {"on": on, "kind": "Radial", "anchors": [face("w3")], "angle": r(-math.pi / 2), "offset": 0.4, "style": "std", "name": "R"}
    diameter = {**radial, "kind": "Diameter", "name": "D"}
    spot = lambda kind, x, y, element: {"on": on, "kind": kind, "position": pt(x, y), "element": element, "offset": pt(0.5, 0.5), "slope_format": "Percent", "style": "std", "name": kind}
    emit_wire("05-dimensions-spots", 5, model, [
        creating("dimensions", "CreateDimension", "DeleteDimension", "d1", angular),
        creating("dimensions", "CreateDimension", "DeleteDimension", "d2", radial),
        creating("dimensions", "CreateDimension", "DeleteDimension", "d3", diameter),
        creating("spots", "CreateSpot", "DeleteSpot", "p1", spot("Elevation", 2.0, 2.0, "f1")),
        creating("spots", "CreateSpot", "DeleteSpot", "p2", spot("Slope", 25.0, 5.0, "t1")),
    ], {
        "d1": {"centre": pt(0, 0), "value_radians": r(math.pi / 2), "text": "90.00°", "arc_radius": 1.5},
        "d2": {"centre": centre, "value": r(radius), "text": f"R {radius:.2f}"},
        "d3": {"centre": centre, "value": r(2 * radius), "text": f"Ø {2 * radius:.2f}"},
        "p1": {"value": r(0.0 - 0.05), "text": "-0.05"},
        "p2": {"slope": 0.1, "text": "10.00 %", "downhill_radians": r(math.pi)},
    })


def details():
    boundary, hole = rect(0, 0, 0.5, 0.3), rect(0.1, 0.1, 0.2, 0.2)
    view = {"building": "b1", "name": "Sill detail", "kind": "Drafting", "depth": 100.0, "scale": 5, "detail": "Fine"}
    on = {"View": {"view": "v1"}}
    length, width = 1.0, 0.16
    n = max(1, int(length / (width / 2) + 0.5))
    zig = [pt(i * length / n, (width / 2) * (1 if i % 2 else -1)) for i in range(n + 1)]
    size, mid = 0.1, 0.5
    brk = [pt(0, 1), pt(mid - size / 4, 1), pt(mid - size / 8, 1 + size / 2), pt(mid + size / 8, 1 - size / 2), pt(mid + size / 4, 1), pt(1, 1)]
    item = lambda shape: {"on": on, "shape": shape, "order": 0}
    emit_wire("06-details-drafting", 6, {}, [
        step("CreateView", {"id": "v1", "view": view}, diff={"views": {"v1": {"Created": view}}}, inverse=[inv("DeleteView", id="v1")]),
        creating("details", "CreateDetail", "DeleteDetail", "k1", item({"Region": {"boundary": boundary, "holes": [hole], "pattern": "concrete"}})),
        creating("details", "CreateDetail", "DeleteDetail", "k2", item({"Insulation": {"start": pt(0, 0), "end": pt(length, 0), "width": width}})),
        creating("details", "CreateDetail", "DeleteDetail", "k3", item({"Break": {"start": pt(0, 1), "end": pt(1, 1), "size": size}})),
    ], {"k1": {"net_area": r(shoelace(boundary) - shoelace(hole))}, "k2": {"path": zig}, "k3": {"path": brk}})


def callouts():
    plan = {"building": "b1", "name": "Ground", "kind": "Plan", "storey": "s0", "depth": 100.0, "scale": 100, "detail": "Medium"}
    crop = {"min": pt(1, 1), "max": pt(3, 2)}
    child = {"building": "b1", "name": "Corner", "detail_of": "v1", "kind": "Plan", "depth": 100.0, "crop": crop, "scale": 20, "detail": "Fine"}
    sheet = {"number": "A-501", "name": "Details", "paper": {"Iso": {"size": "A3"}}, "orientation": "Landscape", "project": "", "drawn_by": "", "checked_by": "", "date": "", "revision": "", "scale_label": ""}
    mark = {"head": pt(0.5, 0.5), "corner_radius": 0.1}
    emit_wire("07-callouts", 7, {"views": {"v1": plan, "v2": child}, "sheets": {"sh1": sheet}, "viewports": {"vp1": {"sheet": "sh1", "view": "v2", "position": pt(20, 20), "scale": 20}}}, [
        step("SetView", {"id": "v2", "callout": mark}, diff={"views": {"v2": {"Patched": {"callout": mark}}}}, inverse=[inv("SetView", id="v2", callout=None)]),
        step("SetViewport", {"id": "vp1", "detail_number": "3"}, diff={"viewports": {"vp1": {"Patched": {"detail_number": "3"}}}}, inverse=[inv("SetViewport", id="vp1", detail_number=None)]),
    ], {"v1_markers": [{"view": "v2", "min": crop["min"], "max": crop["max"], "head": pt(3.5, 2.5), "number": "3", "sheet": "A-501"}]})


def override(rows, collection, mutation, target, fields):
    owner_key, owner, part_key, part = target
    key = f"{owner}.{part}"
    former = rows.get(key)
    held = {} if former is None else dict(former.get("graphic", former))
    before = {k: held.get(k) for k in fields if k != "order"}
    if "order" in fields:
        before["order"] = None if former is None else former.get("order")
    changed = {k: v for k, v in fields.items() if before[k] != v}
    graphic = {k: v for k, v in (former or {}).get("graphic", {}).items()}
    for k, v in changed.items():
        if k != "order":
            graphic.pop(k, None) if v is None else graphic.update({k: v})
    order = changed["order"] if "order" in changed else (former or {}).get("order")
    payload = {owner_key: owner, part_key: part, **fields}
    if not changed or (former is None and not graphic):
        return step(mutation, payload, "rejected", code="NoOp")
    undo = {k: before[k] for k in changed}
    if not graphic:
        del rows[key]
        change = "Deleted"
        undo = {**former["graphic"], **({"order": former["order"]} if "order" in former else {})}
    else:
        record = {("owner" if owner_key != "view" or part_key != "element" else "view"): owner, part_key: part, "graphic": graphic}
        if order is not None:
            record["order"] = order
        rows[key] = record
        change = {"Created": record} if former is None else {"Patched": changed}
    return step(mutation, payload, diff={collection: {key: change}}, inverse=[inv(mutation, **{owner_key: owner, part_key: part}, **undo)])


def merge(layers):
    merged = {}
    for layer in layers:
        merged.update(layer)
    return merged


RGB = lambda red, green, blue: {"r": red, "g": green, "b": blue}
PLAN = {"building": "b1", "name": "Ground", "kind": "Plan", "storey": "s0", "depth": 100.0, "scale": 100, "detail": "Medium"}
FIRE = {"name": "Fire walls", "categories": ["Wall"], "rules": [{"key": {"Field": {"field": "Name"}}, "op": "Contains", "value": "Fire"}]}
EVERY = lambda name: {"name": name, "categories": ["Wall"], "rules": []}


def templates():
    black, red, green = RGB(0.0, 0.0, 0.0), RGB(1.0, 0.0, 0.0), RGB(0.0, 1.0, 0.0)
    categories, filters, elements = {}, {}, {}
    category = lambda key, owner, name, **f: override(categories, "category_overrides", f"Set{key.title()}CategoryOverride", (key, owner, "category", name), f)
    filtered = lambda key, owner, name, **f: override(filters, "filter_overrides", f"Set{key.title()}FilterOverride", (key, owner, "filter", name), f)
    element = lambda name, **f: override(elements, "element_overrides", "SetElementOverride", ("view", "v1", "element", name), f)
    steps = [
        creating("view_templates", "CreateViewTemplate", "DeleteViewTemplate", "tp", {"name": "Fire", "scale": 50}),
        category("template", "tp", "Walls", line_weight=3, colour=black),
        filtered("template", "tp", "fl", colour=red, order=1.0),
        step("SetView", {"id": "v1", "template": "tp"}, diff={"views": {"v1": {"Patched": {"template": "tp"}}}}, inverse=[inv("SetView", id="v1", template=None)]),
        category("view", "v1", "Walls", halftone=True, line_weight=7),
        category("view", "v1", "Ceilings", hidden=True),
        filtered("view", "v1", "fa", line_weight=4, colour=green, order=1.0),
        filtered("view", "v1", "fb", line_weight=5, order=1.0),
    ]
    matching = {"w1": ["fl", "fa", "fb"], "w2": ["fa", "fb"]}

    def effective(wall_id):
        layers = [categories[k]["graphic"] for k in ("v1.Walls", "tp.Walls") if k in categories]
        for owner in ("v1", "tp"):
            own = [row for row in filters.values() if row["owner"] == owner and row["filter"] in matching[wall_id]]
            layers += [row["graphic"] for row in sorted(own, key=lambda row: (row.get("order", 0.0), row["filter"]))]
        return merge(layers + [row["graphic"] for row in elements.values() if row["element"] == wall_id])

    tied = {w: effective(w) for w in matching}
    steps += [
        filtered("view", "v1", "fb", order=0.5),
        element("w2", hidden=True),
        category("view", "v1", "Ceilings", hidden=None),
        category("view", "v1", "Grids", colour=None),
        step("SetViewCategoryOverride", {"view": "tp", "category": "Grids", "hidden": True}, "rejected", code="TargetMissing"),
        step("SetViewCategoryOverride", {"view": "v1", "category": "Grids", "line_weight": 12}, "rejected", code="Invariant"),
    ]
    emit_wire("08-view-templates", 8, {"walls": {"w1": wall((0, 0), (4, 0), name="Fire wall"), "w2": wall((0, 1), (4, 1))}, "views": {"v1": PLAN}, "view_filters": {"fl": FIRE, "fa": EVERY("All walls A"), "fb": EVERY("All walls B")}}, steps, {"v1": {"scale": 50, "tied_order": tied, **{w: effective(w) for w in matching}}})


def concurrent_overrides():
    start = {"owner": "v1", "filter": "fl", "graphic": {"colour": RGB(1.0, 0.0, 0.0)}, "order": 1.0}
    edits = {
        "absent_category_row": ("category_overrides", "SetViewCategoryOverride", ("view", "v1", "category", "Walls"), {}, {"hidden": True}, {"colour": RGB(0.0, 0.0, 1.0)}),
        "filter_row": ("filter_overrides", "SetViewFilterOverride", ("view", "v1", "filter", "fl"), {"v1.fl": start}, {"order": 2.0}, {"line_weight": 5}),
        "element_row": ("element_overrides", "SetElementOverride", ("view", "v1", "element", "w1"), {}, {"halftone": True}, {"line_weight": 2}),
    }
    cases = {}
    for name, (collection, mutation, target, initial, first, second) in edits.items():
        runs, finals = [], []
        for order in ((first, second), (second, first)):
            rows = json.loads(json.dumps(initial))
            runs.append([override(rows, collection, mutation, target, fields) for fields in order])
            finals.append(rows)
        assert finals[0] == finals[1]
        rows = json.loads(json.dumps(finals[0]))
        undo = dict(runs[0][0]["inverse"][0]["payload"])
        undone = override(rows, collection, mutation, target, {k: v for k, v in undo.items() if k not in (target[0], target[2])})
        assert undone["outcome"] == "applied"
        cases[name] = {"initial": {collection: initial}, "orders": [[stepped(row) for row in run] for run in runs], "final": {collection: finals[0]}, "after_undoing_the_first_of_order_1": {collection: rows}}
    body = {"item": 8, "input": {**BASE, "walls": {"w1": wall((0, 0), (4, 0))}, "views": {"v1": PLAN}, "view_filters": {"fl": FIRE}}, "cases": cases}
    (OUT / "08-override-concurrency.json").write_text(json.dumps(body, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")


def lines():
    pens = [0.13, 0.18, 0.25, 0.35, 0.5, 0.7, 1.0, 1.4, 2.0]
    style = {"name": "Hidden", "weight": 2, "pattern": [3.0, -1.5]}
    obj = {"projection_weight": 3, "cut_weight": 6, "line_style": "ls"}
    scale = 50
    mep = {"projection_weight": 2, "cut_weight": 7}
    emit_wire("09-line-styles", 9, {}, [
        creating("line_styles", "CreateLineStyle", "DeleteLineStyle", "ls", style),
        step("SetObjectStyle", {"category": "Walls", "style": obj}, diff={"object_styles": {"Walls": {"Created": obj}}}, inverse=[inv("SetObjectStyle", category="Walls", style=None)]),
        step("DeleteLineStyle", {"id": "ls"}, "rejected", code="TargetReferenced"),
        step("SetObjectStyle", {"category": "Mep", "style": mep}, diff={"object_styles": {"Mep": {"Created": mep}}}, inverse=[inv("SetObjectStyle", category="Mep", style=None)]),
    ], {"scale": scale, "walls_cut_mm": pens[6 - 1], "walls_projection_mm": pens[3 - 1], "categories_mm": {name: {"projection": pens[p - 1], "cut": pens[c - 1]} for name, (p, c) in {"Ceilings": (2, 4), "Ramps": (3, 5), "Components": (2, 4), "Mep": (mep["projection_weight"], mep["cut_weight"])}.items()}, "pattern_model_metres": [r(v * scale / 1000) for v in style["pattern"]]})


def hatches():
    mat = {"name": "C30", "category": "Concrete", "color": {"r": 0.6, "g": 0.6, "b": 0.6}, "density": 2400.0, "conductivity": 2.1, "specific_heat": 880.0}
    emit_wire("04-hatches", 4, {"materials": {"m1": mat}}, [
        step("SetMaterial", {"id": "m1", "surface_hatch": "tile"}, diff={"materials": {"m1": {"Patched": {"surface_hatch": "tile"}}}}, inverse=[inv("SetMaterial", id="m1", surface_hatch=None)]),
        step("SetMaterial", {"id": "m1", "cut_hatch": "nope"}, "rejected", code="TargetMissing"),
    ], {"m1": {"cut": "concrete", "surface": "tile"}})


def foundations():
    strip = {"name": "Strip 600x300", "width": 0.6, "depth": 0.3, "length": 0.6, "material": "c"}
    pad = {"name": "Pad 1500", "width": 1.5, "depth": 0.5, "length": 1.5, "material": "c"}
    base = lambda t, s: {"storey": "s0", "foundation_type": t, "support": s, "top_offset": 0.0, "phase": "New", "name": t}
    f1 = base("ft1", {"Wall": {"wall": "w1", "offset": 0.0}})
    f2 = base("ft2", {"Point": {"position": pt(10, 10), "rotation": 0.0}})
    emit_wire("15-foundations", 15, {"materials": {"c": material("C30", "Concrete")}, "walls": {"w1": wall((0, 0), (8, 0))}, "foundation_types": {"ft1": strip, "ft2": pad}}, [
        creating("foundations", "CreateFoundation", "DeleteFoundation", "f1", f1),
        creating("foundations", "CreateFoundation", "DeleteFoundation", "f2", f2),
    ], {"f1": {"kind": "Strip", "top": 0.0, "bottom": -0.3, "length": 8.0, "volume": r(0.6 * 0.3 * 8)}, "f2": {"kind": "Pad", "top": 0.0, "bottom": -0.5, "volume": r(1.5 * 1.5 * 0.5)}})


def terrain():
    z = lambda x: 0.1 * x
    points = [{"x": float(x), "y": float(y), "z": r(z(x))} for x, y in [(0, 0), (20, 0), (20, 20), (0, 20)]]
    ground = {"site": "site", "name": "Plot", "points": points, "boundary": [], "material": "soil", "contour_interval": 0.5}
    pad = {"terrain": "t1", "name": "Pad", "boundary": rect(8, 8, 12, 12), "elevation": 1.0, "thickness": 0.2, "batter": 0.0, "material": "gravel"}
    cells = 400
    cut = fill = 0.0
    for i in range(cells):
        d = z(8 + (i + 0.5) * 4 / cells) - 1.0
        cut += max(d, 0) * 4 * 4 / cells
        fill += max(-d, 0) * 4 * 4 / cells
    ordered = sorted(points, key=lambda p: (p["x"], p["y"]))
    stored = {**ground, "points": ordered}
    extra = {"x": 10.0, "y": 10.0, "z": r(z(10))}
    edited = sorted(ordered + [extra], key=lambda p: (p["x"], p["y"]))
    emit_wire("16-terrain", 16, {"materials": {"soil": material("Soil", "Other"), "gravel": material("Gravel", "Other")}}, [
        step("CreateTerrain", {"id": "t1", "terrain": ground}, diff={"terrains": {"t1": {"Created": stored}}}, inverse=[inv("DeleteTerrain", id="t1")]),
        creating("building_pads", "CreateBuildingPad", "DeleteBuildingPad", "bp", pad),
        step("EditTerrainPoints", {"id": "t1", "upsert": [extra]}, diff={"terrains": {"t1": {"Patched": {"points": edited}}}}, inverse=[inv("EditTerrainPoints", id="t1", remove=[pt(10, 10)])]),
        step("EditTerrainPoints", {"id": "t1", "upsert": [extra], "remove": [pt(10, 10)]}, "rejected", code="Invariant"),
    ], {"t1": {"plan_area": 400.0, "contours": [{"level": v, "x": v * 10} for v in (0.5, 1.0, 1.5)]}, "bp": {"cut": r(cut), "fill": r(fill)}})


def scopes():
    box = {"building": "b1", "name": "Wing", "origin": pt(2, 1), "rotation": r(math.pi / 6), "width": 4.0, "depth": 2.0, "bottom": -0.5, "top": 6.0}
    plan = {"building": "b1", "name": "Ground", "kind": "Plan", "storey": "s0", "depth": 100.0, "scale": 100, "detail": "Medium"}
    c, s = math.cos(math.pi / 6), math.sin(math.pi / 6)
    corners = [(2 + c * u - s * v, 1 + s * u + c * v) for u, v in [(0, 0), (4, 0), (4, 2), (0, 2)]]
    crop = {"min": pt(min(x for x, _ in corners), min(y for _, y in corners)), "max": pt(max(x for x, _ in corners), max(y for _, y in corners))}
    patch = {"scope_box": "sb", "cut_height": 1.2, "top": 2.3, "bottom": 0.0}
    emit_wire("19-scope-view-range", 19, {"views": {"v1": plan}}, [
        creating("scope_boxes", "CreateScopeBox", "DeleteScopeBox", "sb", box),
        step("SetView", {"id": "v1", **patch}, diff={"views": {"v1": {"Patched": patch}}}, inverse=[inv("SetView", id="v1", scope_box=None, cut_height=None, top=None, bottom=None)]),
        step("SetView", {"id": "v1", "top": 1.0}, "rejected", code="Invariant"),
    ], {"v1": {"crop": crop, "range": {"top": 2.3, "cut": 1.2, "bottom": 0.0}}})


def clouds():
    sheet = {"number": "A-101", "name": "Plan", "paper": {"Iso": {"size": "A3"}}, "orientation": "Landscape", "project": "", "drawn_by": "", "checked_by": "", "date": "", "revision": "", "scale_label": ""}
    ring = [pt(10, 10), pt(50, 10), pt(50, 34), pt(10, 34)]
    cloud = {"on": {"Sheet": {"sheet": "sh1"}}, "revision": "rv", "boundary": ring, "arc": 8.0, "name": ""}
    arcs = sum(math.ceil(math.hypot(b["x"] - a["x"], b["y"] - a["y"]) / 8.0 - 1e-9) for a, b in zip(ring, ring[1:] + ring[:1]))
    emit_wire("20-revision-clouds", 20, {"sheets": {"sh1": sheet}, "sheet_revisions": {"rv": {"sheet": "sh1", "number": "A", "date": "2026-12-23", "description": "Door moved", "author": "AR"}}}, [
        creating("revision_clouds", "CreateRevisionCloud", "DeleteRevisionCloud", "c1", cloud),
    ], {"c1": {"arcs": arcs, "mark": "A"}})


def units():
    value = {"length": "FootInch", "area": "SquareFoot", "volume": "CubicFoot", "angle": "Degree", "slope": "Percent", "length_precision": 4, "area_precision": 1, "volume_precision": 2, "angle_precision": 1}
    project = {"name": "", "description": "", "author": "", "organization": "", "phase_names": [], "number": "", "client": "", "address": "", "status": "", "issue_date": "", "units": {"length": "Metre", "area": "SquareMetre", "volume": "CubicMetre", "angle": "Degree", "slope": "Percent", "length_precision": 2, "area_precision": 2, "volume_precision": 2, "angle_precision": 2}, "pen_widths": []}
    patch = {"number": "2026-014", "client": "Muster AG", "issue_date": "2026-12-23", "units": value}
    total = 12.3456 / 0.0254
    feet = int(total // 12)
    sixteenths = round((total - 12 * feet) * 16)
    whole, rest = divmod(sixteenths, 16)
    g = math.gcd(rest, 16)
    length = f"{feet}' {whole}" + (f" {rest // g}/{16 // g}" if rest else "") + '"'
    emit_wire("24-units-project", 24, {"project": project}, [
        step("SetProjectInfo", patch, diff={"project": patch}, inverse=[inv("SetProjectInfo", number="", client="", issue_date="", units=project["units"])]),
        step("SetProjectInfo", {"issue_date": "23.12.2026"}, "rejected", code="Invariant"),
    ], {"length_of_12.3456_m": length, "area_of_20_m2": f"{20 / 0.3048 ** 2:.1f} ft²"})


def georeference():
    a, e0, n0, h0 = math.pi / 6, 2683000.0, 1248000.0, 400.0
    geo = {"crs": "EPSG:2056", "description": "CH1903+ / LV95", "geodetic_datum": "CH1903+", "vertical_datum": "LN02", "map_projection": "Swiss Oblique Mercator", "map_zone": "", "eastings": e0, "northings": n0, "height": h0, "rotation": r(a), "scale": 1.0}
    x, y = 10.0, 20.0
    spot = {"on": {"Storey": {"storey": "s0"}}, "kind": "Coordinate", "position": pt(x, y), "offset": pt(0, 0), "slope_format": "Percent", "style": "std", "name": ""}
    e, n = e0 + math.cos(a) * x - math.sin(a) * y, n0 + math.sin(a) * x + math.cos(a) * y
    emit_wire("25-georeference", 25, {"spots": {"p1": spot}}, [
        step("SetSite", {"id": "site", "georeference": geo, "true_north": r(-a)}, diff={"sites": {"site": {"Patched": {"georeference": geo, "true_north": r(-a)}}}}, inverse=[inv("SetSite", id="site", georeference=None, true_north=0.0)]),
    ], {"p1": {"easting": round(e, 4), "northing": round(n, 4), "height": h0}, "ifc_map_conversion": {"Eastings": e0, "Northings": n0, "OrthogonalHeight": h0, "XAxisAbscissa": r(math.cos(a)), "XAxisOrdinate": r(math.sin(a)), "Scale": 1.0}, "ifc_true_north": [r(math.sin(a)), r(math.cos(a))]})


def keynotes():
    note = lambda code, text, parent=None: {"code": code, "text": text, **({"parent": parent} if parent else {})}
    emit_wire("10-keynotes", 10, {"walls": {"w1": wall((0, 0), (4, 0)), "w2": wall((0, 1), (4, 1))}, "wall_types": {"wt1": {"name": "Brick", "layers": []}}}, [
        creating("keynotes", "CreateKeynote", "DeleteKeynote", "n1", note("04", "Masonry")),
        creating("keynotes", "CreateKeynote", "DeleteKeynote", "n2", note("04.21", "Clay brick wall", "n1")),
        step("SetElementKeynote", {"id": "wt1", "keynote": "n2"}, diff={"keynote_assignments": {"wt1": {"Created": {"target": "n2"}}}}, inverse=[inv("SetElementKeynote", id="wt1", keynote=None)]),
        step("SetElementKeynote", {"id": "w2", "keynote": "n1"}, diff={"keynote_assignments": {"w2": {"Created": {"target": "n1"}}}}, inverse=[inv("SetElementKeynote", id="w2", keynote=None)]),
        step("DeleteKeynote", {"id": "n1"}, "rejected", code="TargetReferenced"),
    ], {"tag_text": {"w1": "04.21", "w2": "04"}, "legend": [["04", "Masonry", 1], ["04.21", "Clay brick wall", 1]]})


def roofs():
    footprint = rect(0, 0, 10, 6)
    roof = lambda shape: {"storey": "s0", "roof_type": "rt", "footprint": footprint, "shape": shape, "overhang": 0.0, "base_offset": 0.0, "phase": "New", "name": ""}
    d = math.radians
    shapes = {
        "r1": {"Gambrel": {"lower_pitch": r(d(60)), "upper_pitch": r(d(30)), "break_run": 1.0, "ridge_direction": 0.0}},
        "r2": {"Barrel": {"rise": 1.5, "ridge_direction": 0.0}},
        "r3": {"Butterfly": {"pitch": r(d(10)), "ridge_direction": 0.0}},
        "r4": {"PerEdge": {"edges": [{"slope": r(d(30))}, {}, {"slope": r(d(30))}, {}]}},
    }
    emit_wire("18-roof-shapes", 18, {}, [creating("roofs", "CreateRoof", "DeleteRoof", k, roof(s)) for k, s in shapes.items()], {
        "r1": {"ridge_height": r(math.tan(d(60)) + 2 * math.tan(d(30)))},
        "r2": {"ridge_height": 1.5, "radius": r((3 ** 2 + 1.5 ** 2) / (2 * 1.5))},
        "r3": {"eave_height": r(3 * math.tan(d(10))), "valley_height": 0.0},
        "r4": {"ridge_height": r(3 * math.tan(d(30))), "ridge_length": 10.0},
    })


def winders():
    stair = {"storey": "s0", "start": pt(0, 0), "direction": 0.0, "width": 1.0, "flight": {"LTurn": {"split": 0.5, "turn": "Left"}}, "top": {"Unconnected": {"height": 3.0}}, "max_riser": 0.18, "min_tread": 0.25, "stringer": {"kind": "Closed", "width": 0.05, "depth": 0.25}, "nosing": 0.0, "tread_thickness": 0.05, "riser": "Closed", "landing_depth": 1.0, "winders": 0, "phase": "New", "name": ""}
    risers = math.ceil(3.0 / 0.18 - 1e-9)
    emit_wire("14-winders", 14, {"stairs": {"st": stair}}, [
        step("SetStair", {"id": "st", "winders": 3}, diff={"stairs": {"st": {"Patched": {"winders": 3}}}}, inverse=[inv("SetStair", id="st", winders=0)]),
        step("SetStair", {"id": "st", "winders": 9}, "rejected", code="Invariant"),
    ], {"st": {"risers": risers, "riser_height": r(3.0 / risers), "treads": risers - 1, "winder_treads": 3, "straight_treads": risers - 4, "winder_angle_radians": r(math.pi / 2 / 3)}})


for build in (pins, hatches, dimensions, details, callouts, templates, concurrent_overrides, lines, keynotes, winders, foundations, terrain, roofs, scopes, clouds, units, georeference):
    build()
print(len(list(OUT.glob("*.json"))))
