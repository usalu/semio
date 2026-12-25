"""🧫️ Writes the committed case quintets, `.feature` rows and oracle catalog entries of the 46 mutation kinds of schema 1223 and of the 20 design-option, workset, support and load kinds the case already listed into the private copy and checks them.

Run: python3 -I schema-tests-1223.py (idempotent). Expected values are authored here; `after` is `before` with the authored diff applied by the standard library,
and every authored diff is checked to be exactly minimal. Documents are validated against the JSON mirrors."""
import copy
import json
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
ANY = pathlib.Path.home() / ".frz/features1223/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
FIXTURES = ANY / "🧪️tests/🧫️fixtures/🧬️mutations"
MUTATIONS = ANY / "🧬️schema/🧬️mutations"
FEATURE = ANY / "🧪️tests/🏙️mutate-model-1-any/🥒️.feature"
CATALOG = ANY / "🔮️oracles/🔣️.json"

LEAVES = {re.sub(r"^[^a-z]+", "", d.name): d.name for d in MUTATIONS.iterdir() if (d / "🔣️.json").is_file()}
ASSIGNED = {"template", "hidden", "halftone", "line_weight", "line_style", "colour", "pattern", "order"}
ROWS_OF = {"element_overrides", "category_overrides", "filter_overrides"}


def p(x, y):
    return {"x": x, "y": y}


def ring(x0, y0, x1, y1):
    return [{"point": p(x, y), "bulge": 0.0} for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]


def p3(x, y, z):
    return {"x": x, "y": y, "z": z}


COLLECTIONS = "materials wall_types slab_types roof_types column_types beam_types window_types door_types sites buildings storeys grids walls curtain_walls columns beams slabs roofs openings stairs railings spaces properties classifications".split()


def material(name, category):
    return {"name": name, "category": category, "color": {"r": 0.6, "g": 0.6, "b": 0.6}, "density": 2000, "conductivity": 1.5, "specific_heat": 900}


def base():
    """📸️ A small house holding one record of every kind the cases touch."""
    model = {name: {} for name in COLLECTIONS}
    model["schema"] = "s.bim.model@1"
    model["project"] = {"name": "Model", "description": "", "author": "", "organization": "", "phase_names": []}
    model["materials"] = {"m-concrete": material("Concrete", "Concrete")}
    model["wall_types"] = {"wt-300": {"name": "Concrete 300", "layers": [{"material": "m-concrete", "thickness": 0.3, "function": "Structure"}]}}
    model["sites"] = {"site-1": {"name": "Plot", "latitude": 47, "longitude": 8, "elevation": 100, "true_north": 0, "boundary": []}}
    model["buildings"] = {"bldg-1": {"site": "site-1", "name": "House", "origin": p(0, 0), "rotation": 0, "elevation": 0}}
    model["storeys"] = {"st-ground": {"building": "bldg-1", "name": "Ground", "level": 0, "height": 3}}
    model["walls"] = {"w-south": {"storey": "st-ground", "wall_type": "wt-300", "axis": {"Line": {"start": p(0, 0), "end": p(8, 0)}}, "location": "Center", "base_offset": 0, "top": {"Unconnected": {"height": 3}}, "phase": "New", "name": "South"}}
    model["views"] = {"v-ground": {"building": "bldg-1", "name": "Ground", "kind": "Plan", "storey": "st-ground", "depth": 100, "scale": 100, "detail": "Medium"}}
    model["sheets"] = {"sh-1": {"number": "A-101", "name": "Plan", "paper": {"Iso": {"size": "A3"}}, "orientation": "Landscape", "project": "", "drawn_by": "", "checked_by": "", "date": "", "revision": "", "scale_label": ""}}
    model["sheet_revisions"] = {"rv-a": {"sheet": "sh-1", "number": "A", "date": "2026-12-23", "description": "Door moved", "author": "AR"}}
    model["annotation_styles"] = {"std": {"name": "Standard", "text_height": 2.5, "terminator": "Arrow", "unit": "Metre", "precision": 2, "mark_size": 1.5, "gap": 1, "overshoot": 2}}
    return model


SPOT = {"on": {"Storey": {"storey": "st-ground"}}, "kind": "Elevation", "position": p(2, 2), "offset": p(0.5, 0.5), "slope_format": "Percent", "style": "std", "name": "Level"}
DETAIL = {"on": {"View": {"view": "v-ground"}}, "shape": {"Insulation": {"start": p(0, 0), "end": p(1, 0), "width": 0.2}}, "order": 0}
TEMPLATE = {"name": "Fire", "scale": 50}
FILTER = {"name": "All walls", "categories": ["Wall"], "rules": []}
LINE_STYLE = {"name": "Hidden", "weight": 2, "pattern": [3.0, -1.5]}
OBJECT_STYLE = {"projection_weight": 3, "cut_weight": 6}
SCOPE = {"building": "bldg-1", "name": "Wing", "origin": p(2, 1), "rotation": 0, "width": 4, "depth": 2, "bottom": -0.5, "top": 6}
CLOUD = {"on": {"Sheet": {"sheet": "sh-1"}}, "revision": "rv-a", "boundary": [p(10, 10), p(50, 10), p(50, 34), p(10, 34)], "arc": 8, "name": ""}
KEYNOTE = {"code": "04", "text": "Masonry"}
FOUNDATION_TYPE = {"name": "Strip 600x300", "width": 0.6, "depth": 0.3, "length": 0.6, "material": "m-concrete"}
FOUNDATION = {"storey": "st-ground", "foundation_type": "ft-strip", "support": {"Wall": {"wall": "w-south", "offset": 0.0}}, "top_offset": 0, "phase": "New", "name": "Strip"}
POINTS = [p3(0, 0, 0), p3(0, 20, 0), p3(20, 0, 2), p3(20, 20, 2)]
TERRAIN = {"site": "site-1", "name": "Plot", "points": POINTS, "boundary": [], "material": "m-concrete", "contour_interval": 0.5}
PAD = {"terrain": "t-1", "name": "Pad", "boundary": ring(8, 8, 12, 12), "elevation": 1, "thickness": 0.2, "batter": 0, "material": "m-concrete"}
PIN = {"reason": "surveyed"}


def having(**collections):
    model = base()
    for name, records in collections.items():
        model.setdefault(name, {}).update(copy.deepcopy(records))
    return model


def apply(model, diff):
    """🩹️ `model` with the keyed `diff` applied."""
    after = copy.deepcopy(model)
    for section, rows in diff.items():
        for key, row in rows.items():
            records = after.setdefault(section, {})
            if row["entry"] == "Deleted":
                assert key in records, (section, key)
                del records[key]
            elif row["entry"] == "Created":
                assert key not in records, (section, key)
                records[key] = copy.deepcopy(row["value"])
            else:
                record = records[key]
                for field, value in row["value"].items():
                    if isinstance(value, dict) and list(value) == ["value"]:
                        value = value["value"]
                    target = record["graphic"] if section in ROWS_OF and field != "order" else record
                    assert target.get(field) != value, ("restated", section, key, field)
                    if value is None:
                        target.pop(field, None)
                    else:
                        target[field] = value
        if not after[section] and section not in COLLECTIONS:
            del after[section]
    return after


def created(section, key, value):
    return {section: {key: {"entry": "Created", "value": value}}}


def patched(section, key, **value):
    return {section: {key: {"entry": "Patched", "value": value}}}


def deleted(section, key):
    return {section: {key: {"entry": "Deleted"}}}


CASES = {}


def applied(kind, case, before, payload, diff):
    CASES.setdefault(kind, []).append((case, before, payload, diff, None))


def rejected(kind, case, before, payload, code, *path):
    CASES.setdefault(kind, []).append((case, before, payload, {}, {"status": "rejected", "code": f"mutation.{code}", "path": list(path)}))


def library(noun, collection, ident, record, field, value, field_key=None):
    """📚️ The create, set and delete cases of one plain record collection."""
    singular = field_key or collection[:-1]
    held = having(**{collection: {ident: record}})
    applied(f"create-{noun}", "✅️creates", base() if collection != "building_pads" else having(terrains={"t-1": TERRAIN}), {"id": ident, singular: record}, created(collection, ident, record))
    rejected(f"create-{noun}", "🚫️id-taken", held, {"id": ident, singular: record}, "duplicate-id", ident)
    if field:
        applied(f"set-{noun}", "✅️changes", held, {"id": ident, field: value}, patched(collection, ident, **{field: value}))
        rejected(f"set-{noun}", "🚫️missing", base(), {"id": ident, field: value}, "target-missing", ident)


def removal(noun, collection, ident, record, before=None):
    applied(f"delete-{noun}", "✅️deletes", before or having(**{collection: {ident: record}}), {"id": ident}, deleted(collection, ident))
    rejected(f"delete-{noun}", "🚫️missing", base(), {"id": ident}, "target-missing", ident)


applied("pin-elements", "✅️pins", base(), {"ids": ["w-south"], "reason": "surveyed"}, created("pins", "w-south", PIN))
rejected("pin-elements", "🚫️missing", base(), {"ids": ["w-attic"], "reason": "surveyed"}, "target-missing", "w-attic")
applied("unpin-elements", "✅️unpins", having(pins={"w-south": PIN}), {"ids": ["w-south"]}, deleted("pins", "w-south"))
rejected("unpin-elements", "🚫️not-pinned", base(), {"ids": ["w-south"]}, "no-op", "ids")

library("spot", "spots", "p-1", SPOT, "name", "Sill level")
removal("spot", "spots", "p-1", SPOT)
library("detail", "details", "k-1", DETAIL, "order", 2)
removal("detail", "details", "k-1", DETAIL)
library("view-template", "view_templates", "tp-fire", TEMPLATE, "name", "Fire plan", "view_template")
removal("view-template", "view_templates", "tp-fire", TEMPLATE)
library("view-filter", "view_filters", "fl-walls", FILTER, "name", "Walls", "view_filter")
removal("view-filter", "view_filters", "fl-walls", FILTER)

FILTERS = {"view_filters": {"fl-walls": FILTER}}
TEMPLATES = {"view_templates": {"tp-fire": TEMPLATE}}
for kind, section, owner_field, owner, second, extra, hold, missing in (
    ("set-element-override", "element_overrides", "view", "v-ground", ("element", "w-south"), {"view": "v-ground", "element": "w-south"}, {}, "view"),
    ("set-view-category-override", "category_overrides", "view", "v-ground", ("category", "Walls"), {"owner": "v-ground", "category": "Walls"}, {}, "view"),
    ("set-view-filter-override", "filter_overrides", "view", "v-ground", ("filter", "fl-walls"), {"owner": "v-ground", "filter": "fl-walls"}, FILTERS, "view"),
    ("set-template-category-override", "category_overrides", "template", "tp-fire", ("category", "Walls"), {"owner": "tp-fire", "category": "Walls"}, TEMPLATES, "template"),
    ("set-template-filter-override", "filter_overrides", "template", "tp-fire", ("filter", "fl-walls"), {"owner": "tp-fire", "filter": "fl-walls"}, {**TEMPLATES, **FILTERS}, "template"),
):
    key = f"{owner}.{second[1]}"
    payload = {owner_field: owner, second[0]: second[1], "halftone": {"value": True}}
    applied(kind, "✅️sets", having(**hold), payload, created(section, key, {**extra, "graphic": {"halftone": True}}))
    rejected(kind, "🚫️missing", having(**hold), {**payload, owner_field: "nowhere"}, "target-missing", missing)

library("line-style", "line_styles", "ls-hidden", LINE_STYLE, "weight", 3, "line_style")
removal("line-style", "line_styles", "ls-hidden", LINE_STYLE)
rejected("delete-line-style", "🔗️referenced", having(line_styles={"ls-hidden": LINE_STYLE}, object_styles={"Walls": {**OBJECT_STYLE, "line_style": "ls-hidden"}}), {"id": "ls-hidden"}, "target-referenced", "ls-hidden")
applied("set-object-style", "✅️sets", base(), {"category": "Walls", "style": OBJECT_STYLE}, created("object_styles", "Walls", OBJECT_STYLE))
rejected("set-object-style", "🚫️pen-out-of-range", base(), {"category": "Walls", "style": {"projection_weight": 12, "cut_weight": 6}}, "invariant", "style", "projection_weight")

library("scope-box", "scope_boxes", "sb-wing", SCOPE, "name", "East wing", "scope_box")
removal("scope-box", "scope_boxes", "sb-wing", SCOPE)
library("revision-cloud", "revision_clouds", "c-1", CLOUD, "name", "Door", "revision_cloud")
removal("revision-cloud", "revision_clouds", "c-1", CLOUD)
library("keynote", "keynotes", "n-04", KEYNOTE, "text", "Masonry work")
removal("keynote", "keynotes", "n-04", KEYNOTE)
applied("set-element-keynote", "✅️assigns", having(keynotes={"n-04": KEYNOTE}), {"id": "w-south", "keynote": "n-04"}, created("keynote_assignments", "w-south", {"target": "n-04"}))
rejected("set-element-keynote", "🚫️keynote-missing", base(), {"id": "w-south", "keynote": "n-04"}, "target-missing", "n-04")

TYPES = {"foundation_types": {"ft-strip": FOUNDATION_TYPE}}
library("foundation-type", "foundation_types", "ft-strip", FOUNDATION_TYPE, "name", "Strip footing", "foundation_type")
removal("foundation-type", "foundation_types", "ft-strip", FOUNDATION_TYPE)
rejected("delete-foundation-type", "🔗️referenced", having(**TYPES, foundations={"f-1": FOUNDATION}), {"id": "ft-strip"}, "target-referenced", "ft-strip")
library("foundation", "foundations", "f-1", FOUNDATION, "top_offset", -0.2)
removal("foundation", "foundations", "f-1", FOUNDATION, having(**TYPES, foundations={"f-1": FOUNDATION}))
for index, (case, before, payload, diff, outcome) in enumerate(CASES["create-foundation"]):
    before.setdefault("foundation_types", {})["ft-strip"] = FOUNDATION_TYPE
for case, before, payload, diff, outcome in CASES["set-foundation"]:
    before.setdefault("foundation_types", {})["ft-strip"] = FOUNDATION_TYPE

library("terrain", "terrains", "t-1", TERRAIN, "contour_interval", 1)
removal("terrain", "terrains", "t-1", TERRAIN)
RAISED = [*POINTS[:3], p3(20, 20, 3)]
applied("edit-terrain-points", "✅️raises-a-corner", having(terrains={"t-1": TERRAIN}), {"id": "t-1", "upsert": [p3(20, 20, 3)], "remove": []}, patched("terrains", "t-1", points=RAISED))
rejected("edit-terrain-points", "🚫️missing", base(), {"id": "t-1", "upsert": [p3(20, 20, 3)], "remove": []}, "target-missing", "t-1")
library("building-pad", "building_pads", "bp-1", PAD, "elevation", 1.5, "building_pad")
for case, before, payload, diff, outcome in CASES["set-building-pad"]:
    before.setdefault("terrains", {})["t-1"] = TERRAIN
removal("building-pad", "building_pads", "bp-1", PAD, having(terrains={"t-1": TERRAIN}, building_pads={"bp-1": PAD}))


LOCATION = {"Line": {"start": 0, "end": 1}}
SUPPORT = {"name": "Base line", "member": "w-south", "location": LOCATION, "offset": p3(0, 0, 0), "restraints": {"x": True, "y": True, "z": True, "rx": False, "ry": False, "rz": False}}
LOAD_CASE = {"name": "Self weight", "category": "Dead", "factor": 1.35}
LOAD = {"name": "Parapet", "load_case": "lc-dead", "member": "w-south", "location": LOCATION, "force": p3(0, 0, -2.5), "moment": p3(0, 0, 0)}
library("support", "supports", "su-1", SUPPORT, "name", "Footing line")
removal("support", "supports", "su-1", SUPPORT)
library("load-case", "load_cases", "lc-dead", LOAD_CASE, "factor", 1.5, "load_case")
removal("load-case", "load_cases", "lc-dead", LOAD_CASE)
library("load", "loads", "lo-1", LOAD, "name", "Parapet weight")
removal("load", "loads", "lo-1", LOAD)
for kind in ("create-load", "set-load"):
    for case, before, payload, diff, outcome in CASES[kind]:
        before.setdefault("load_cases", {})["lc-dead"] = LOAD_CASE

COMMITTED = {}
for kind in "create-option-group set-option-group delete-option-group create-design-option set-design-option delete-design-option create-workset set-workset delete-workset set-element-option set-element-workset".split():
    folder = FIXTURES / LEAVES[kind] / "✅️basic"
    read = lambda name: json.loads((folder / name / "🔣️.json").read_text(encoding="utf-8"))
    payload = {k: v for k, v in read("🦠️mutation").items() if k != "mutation"}
    COMMITTED[kind] = ("✅️basic", read("📸️snapshot/⬅️before"), payload, read("🔺️diff"), None)
    CASES[kind] = [COMMITTED[kind]]
    if kind.startswith("create-"):
        rejected(kind, "🚫️id-taken", read("📸️snapshot/➡️after"), payload, "duplicate-id", payload["id"])
    else:
        missing = {**payload, "id": "nowhere"}
        rejected(kind, "🚫️missing", read("📸️snapshot/⬅️before"), missing, "target-missing", "nowhere")

def camel(kind):
    head, *rest = kind.split("-")
    return head + "".join(word.title() for word in rest)


def operation(kind, payload):
    return {"mutation": camel(kind), **payload}


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


mirrors = {"__file__": str(HERE / "schema-mirrors-1223-fixtures.py")}
exec((HERE / "schema-mirrors-1223-fixtures.py").read_text(encoding="utf-8").split("def mutation(entry)")[0], mirrors)
check, snapshot_schema, diff_schema, mutations_schema = (mirrors[name] for name in ("check", "snapshot", "diff", "mutations"))


def normal(value):
    if isinstance(value, dict):
        return {k: normal(v) for k, v in value.items() if v is not None}
    return [normal(v) for v in value] if isinstance(value, list) else value


problems = []
for kind, rows in CASES.items():
    leaf = LEAVES[kind]
    for case, before, payload, diff, outcome in rows:
        if rows[0] is COMMITTED.get(kind) and case == rows[0][0]:
            continue
        after = apply(before, diff)
        folder = FIXTURES / leaf / case
        documents = {"📸️snapshot/⬅️before": before, "📸️snapshot/➡️after": after, "🦠️mutation": operation(kind, payload), "🔺️diff": diff, "🎯️outcome": outcome or {"status": "applied"}}
        for name, value in documents.items():
            write(folder / name / "🔣️.json", value)
        at = f"{kind}/{case}"
        for label, value in (("before", before), ("after", after)):
            problems += [f"{at} {label} {e}" for e in check(value, snapshot_schema, snapshot_schema)]
        if not outcome:
            problems += [f"{at} mutation {e}" for e in check(operation(kind, payload), mutations_schema, mutations_schema)]
            problems += [f"{at} diff {e}" for e in check(diff, diff_schema, diff_schema)]
            if before == after:
                problems.append(f"{at} applied but unchanged")

UPPER = {"building": "bldg-1", "name": "First", "level": 1, "height": 3}
HELD = having(**TYPES, storeys={"st-first": UPPER}, foundations={"f-1": FOUNDATION}, keynotes={"n-04": KEYNOTE}, keynote_assignments={"w-south": {"target": "n-04"}})
WALL = HELD["walls"]["w-south"]
HALF = {**WALL, "axis": {"Line": {"start": p(2, 0), "end": p(8, 0)}}}
SPLIT = {**created("walls", "w-new", HALF), **created("foundations", "f-1-w-new", {**FOUNDATION, "support": {"Wall": {"wall": "w-new", "offset": 0.0}}}), **created("keynote_assignments", "w-new", {"target": "n-04"})}
SPLIT["walls"]["w-south"] = {"entry": "Patched", "value": {"axis": {"Line": {"start": p(0, 0), "end": p(2, 0)}}}}
PINNED = copy.deepcopy(HELD)
PINNED["pins"] = {"f-1": PIN}
EXTRA = {
    "split-wall": [("🦶️carries-foundation-and-keynote", HELD, {"id": "w-south", "t": 0.25, "new_id": "w-new"}, SPLIT, None)],
    "set-element-storey": [
        ("🦶️takes-the-foundation-along", HELD, {"id": "w-south", "storey": "st-first"}, {**patched("walls", "w-south", storey="st-first"), **patched("foundations", "f-1", storey="st-first")}, None),
        ("📌️pinned-foundation-stays", PINNED, {"id": "w-south", "storey": "st-first"}, {}, {"status": "rejected", "code": "mutation.invariant", "path": ["f-1"]}),
    ],
}
for kind, rows in EXTRA.items():
    for case, before, payload, diff, outcome in rows:
        documents = {"📸️snapshot/⬅️before": before, "📸️snapshot/➡️after": apply(before, diff), "🦠️mutation": operation(kind, payload), "🔺️diff": diff, "🎯️outcome": outcome or {"status": "applied"}}
        for name, value in documents.items():
            write(FIXTURES / LEAVES[kind] / case / name / "🔣️.json", value)
        for label in ("📸️snapshot/⬅️before", "📸️snapshot/➡️after"):
            problems += [f"{kind}/{case} {e}" for e in check(documents[label], snapshot_schema, snapshot_schema)]
        problems += [f"{kind}/{case} {e}" for e in check(operation(kind, payload), mutations_schema, mutations_schema) + check(diff, diff_schema, diff_schema)]

kinds = list(LEAVES)
order = [kind for kind in re.findall(r'"([a-z-]+)"', (ANY / "🧪️tests/🏙️mutate-model-1-any/🦀️.rs").read_text().split("const KINDS")[1].split("];")[0]) if kind in CASES]
assert len(CASES) == 66 and len(order) == 66, (len(CASES), len(order), sorted(set(CASES) - set(order)))

lines = FEATURE.read_text(encoding="utf-8").split("\n")
out, table = [], []
for line in lines + [""]:
    if line.lstrip().startswith("|"):
        table.append(line)
        continue
    if table:
        header, body = table[0], [row for row in table[1:] if row.split("|")[1].strip() not in CASES]
        names = [cell.strip() for cell in header.split("|")[1:-1]]
        indent = header[: header.index("|")]
        for kind in order:
            case, before, payload, diff, outcome = next(row for row in CASES[kind] if not row[4])
            values = {"id": kind, "params": json.dumps(operation(kind, payload), ensure_ascii=False, separators=(",", ":")), "dir": LEAVES[kind], "fixture": case}
            assert set(names) <= set(values), names
            body.append(indent + "| " + " | ".join(values[name] for name in names) + " |")
        widths = [max(len(row.split("|")[i + 1].strip()) for row in [header, *body]) for i in range(len(names))]
        out += [indent + "| " + " | ".join(cell.strip().ljust(width) for cell, width in zip(row.split("|")[1:-1], widths)) + " |" for row in [header, *body]]
        table = []
    out.append(line)
FEATURE.write_text("\n".join(out[:-1]), encoding="utf-8")

catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
bim = catalog["mutationCatalogs"][0]
manifest = catalog["mutationManifests"][0]
listed = next(value for value in manifest.values() if isinstance(value, list) and value and isinstance(value[0], dict) and "productionDispatch" in value[0])


def vector(kind):
    return {"mutationId": kind, "sourceMutationDirectoryName": LEAVES[kind], "mutationDirectoryName": LEAVES[kind], "scenarios": [{"id": re.sub(r"^[^a-z]+", "", case), "directoryName": case} for case, *_ in CASES[kind]]}


def entry(kind):
    template = copy.deepcopy(next(row for row in listed if row["id"] == "rename-storey"))
    template.update(id=kind)
    template["productionDispatch"].update(operation=kind, variant=camel(kind)[0].upper() + camel(kind)[1:])
    return template


bim["vectors"] = [row for row in bim["vectors"] if row["mutationId"] not in CASES] + [vector(kind) for kind in order]
bim["kinds"] = [kind for kind in bim["kinds"] if kind not in CASES] + order
for row in bim["vectors"]:
    for case, *_ in EXTRA.get(row["mutationId"], []):
        if all(known["directoryName"] != case for known in row["scenarios"]):
            row["scenarios"].append({"id": re.sub(r"^[^a-z]+", "", case), "directoryName": case})
listed[:] = [row for row in listed if row["id"] not in CASES] + [entry(kind) for kind in order]
indent = 2
CATALOG.write_text(json.dumps(catalog, indent=indent, ensure_ascii=False) + "\n", encoding="utf-8")

for leaf in sorted(FIXTURES.iterdir()):
    for case in sorted(leaf.iterdir()):
        longest = max((len(str(path.relative_to(pathlib.Path.home() / ".frz/features1223"))) for path in case.rglob("*.json")), default=0)
        if longest + len("/Users/ueli/Documents/semio/") > 256 and re.sub(r"^[^a-z]+", "", leaf.name) in CASES:
            problems.append(f"path too long {leaf.name}/{case.name}")

listed_kinds = set(bim["kinds"])
print("kinds", len(listed_kinds), "leaves", len(LEAVES), "without catalog", sorted(set(LEAVES) - listed_kinds), "without leaf", sorted(listed_kinds - set(LEAVES)))
print("cases", sum(len(rows) for rows in CASES.values()))
print("\n".join(problems[:60]) or "OK", len(problems))
