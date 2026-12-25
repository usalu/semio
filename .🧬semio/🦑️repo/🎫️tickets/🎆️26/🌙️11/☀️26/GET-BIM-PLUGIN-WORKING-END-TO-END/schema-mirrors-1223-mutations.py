U = "🧬️schema/🧬️mutations/"


def pair(en, de):
    return {"en": en, "de": de}


OPTIONS = {
    "DetailLevel": {"Coarse": ("Coarse", "Grob"), "Medium": ("Medium", "Mittel"), "Fine": ("Fine", "Fein")},
    "Phase": {"Existing": ("Existing", "Bestand"), "New": ("New", "Neubau"), "Demolished": ("Demolished", "Abbruch"), "Temporary": ("Temporary", "Temporär")},
    "SlopeFormat": {"Percent": ("Percent", "Prozent"), "Ratio": ("Ratio", "Verhältnis"), "Degrees": ("Degrees", "Grad")},
    "ViewCategory": {
        "Walls": ("Walls", "Wände"), "CurtainWalls": ("Curtain walls", "Vorhangfassaden"), "Columns": ("Columns", "Stützen"), "Beams": ("Beams", "Träger"),
        "Slabs": ("Slabs", "Decken"), "Roofs": ("Roofs", "Dächer"), "Openings": ("Openings", "Öffnungen"), "Stairs": ("Stairs", "Treppen"),
        "Railings": ("Railings", "Geländer"), "Spaces": ("Spaces", "Räume"), "Grids": ("Grids", "Raster"), "Markers": ("Markers", "Markierungen"),
        "Foundations": ("Foundations", "Fundamente"), "Terrain": ("Terrain", "Gelände"), "Details": ("Details", "Details"), "Ceilings": ("Ceilings", "Unterdecken"),
        "Ramps": ("Ramps", "Rampen"), "Components": ("Components", "Bauteile"), "Mep": ("MEP", "Haustechnik"),
    },
}
REFERENCES = {
    "element": "element", "ids": "element", "view": "view", "filter": "view-filter", "template": "view-template", "building": "building",
    "storey": "storey", "material": "material", "line_style": "line-style", "parent": "keynote", "keynote": "keynote", "site": "site",
    "terrain": "terrain", "foundation_type": "foundation-type", "scope_box": "scope-box", "revision": "sheet-revision", "cut_hatch": "hatch", "surface_hatch": "hatch",
}
TARGET_KINDS = {"set-element-keynote": "element"}


def is_complex(t):
    return is_list(t) or not (t in SCALARS or t in OPTIONS)


def ui_for(mutation, f, order):
    name, t = f["name"], f["type"]
    en, de = m.LABELS.get(name, (None, None))
    target = name in ("id", "ids") and not mutation.startswith("create-")
    if mutation.startswith("create-") and name != "id":
        entity = mutation.removeprefix("create-").replace("-", "_")
        if name == entity:
            label = next(x for x in m.MUTATIONS if x["kind"] == mutation)
            en = label["en"].removeprefix("Create ").capitalize()
            de = label["de"].removesuffix(" erstellen")
    widget = "reference" if target or name in REFERENCES else "select" if t in OPTIONS else "toggle" if t == "bool" else "stepper" if t in ("f64", "u8", "u32", "i32") else "text" if t == "str" else "hidden"
    if name == "scope_box" or (not target and is_complex(t) and name not in REFERENCES):
        widget = "reference" if name == "scope_box" else "hidden"
    ui = {"widget": widget, "role": "target" if target else "value", "label": pair(en, de)}
    if widget == "reference":
        ui["ref"] = {"kind": TARGET_KINDS.get(mutation) or (mutation.split("-", 1)[1].removesuffix("-terrain-points") if target and name == "id" else REFERENCES.get(name, "element"))}
        if mutation == "edit-terrain-points" and name == "id":
            ui["ref"] = {"kind": "terrain"}
    if widget == "select":
        ui["options"] = {k: pair(*v) for k, v in OPTIONS[t].items()}
    ui["group"] = "target" if target else "identity" if name in ("id", "name", "code") else "value"
    ui["order"] = order
    return ui


def payload_property(mutation, f, order):
    ui = ui_for(mutation, f, order)
    if f["kind"] == "a":
        inner = {k: v for k, v in ui.items() if k not in ("group", "order")}
        outer = {k: ui[k] for k in ("role", "label", "group", "order")}
        value = {"oneOf": [json_type(f, ART), {"type": "null"}], "x-semio-ui": inner}
        return {"type": "object", "additionalProperties": False, "required": ["value"], "properties": {"value": value}, "x-semio-ui": outer}
    if f["kind"] == "n":
        return {"oneOf": [json_type(f, ART), {"type": "null"}], "x-semio-ui": ui}
    return {**json_type(f, ART), "x-semio-ui": ui}


def leaf_schema(mutation):
    kind = mutation["kind"]
    out = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "$id": MUTATION_ID.format(kind),
        "title": pascal(kind),
        "type": "object",
        "additionalProperties": False,
        "required": ["mutation", *[f["name"] for f in mutation["fields"] if f["kind"] == "r"]],
    }
    if mutation["inverse"]:
        out["x-semio-inverse-rows"] = {"bounded": mutation["inverse"]}
    out["properties"] = {"mutation": {"const": camel(kind)}}
    for i, f in enumerate(mutation["fields"], 1):
        out["properties"][f["name"]] = payload_property(kind, f, i * 10)
    return out


for mutation in m.MUTATIONS:
    path = U + f"{mutation['emoji']}{mutation['kind']}/🧬️schema/🔣️.json"
    save(path, json.dumps(leaf_schema(mutation), indent=2, ensure_ascii=False) + "\n")

leaf_of = {p.name.split("️", 1)[1]: p.name for p in (BASE / U).iterdir() if "️" in p.name}
for kind, fields in m.CHANGED_MUTATIONS.items():
    path = U + f"{leaf_of[kind]}/🧬️schema/🔣️.json"
    data = load_json(path)
    props = data["properties"]
    if kind == "set-view":
        del props["hidden"]
    order = max(p.get("x-semio-ui", {}).get("order", 0) for p in props.values())
    for i, f in enumerate(fields, 1):
        props[f["name"]] = payload_property(kind, f, order + 10 * i)
    save_json(path, data)

# ---- aggregate JSON
data = load_json(U + "🔣️.json")
data["oneOf"] += [{"$ref": MUTATION_ID.format(x["kind"])} for x in m.MUTATIONS]
save_json(U + "🔣️.json", data)


# ---- TypeScript
def ts_member(f):
    t = ts_type(f["type"])
    if f["kind"] == "a":
        return f"  {f['name']}?: {{ value: {t} | null }};\n"
    if f["kind"] == "n":
        return f"  {f['name']}?: {t} | null;\n"
    return f"  {f['name']}{'' if f['kind'] == 'r' else '?'}: {t};\n"


def type_names(fields):
    out = set()
    for f in fields:
        t = f["type"]
        while is_list(t):
            t = t[1]
        if t not in SCALARS:
            out.add(t)
    return out


def ts_import_types(path, wanted, source):
    text = read(path)
    imported = set()
    for block in re.findall(r"^import type \{([^}]*)\}", text, re.M):
        imported |= {x.strip() for x in block.split(",")}
    missing = sorted(wanted - imported)
    if missing:
        head = text.split("\n", 1)
        save(path, head[0] + f'\nimport type {{ {", ".join(missing)} }} from "{source}";\n' + head[1])


groups = {}
for mutation in m.MUTATIONS:
    groups.setdefault(mutation["group"], []).append(mutation)
owner_of = {}
for path in (BASE / U).glob("*/🟦️.ts"):
    for name in re.findall(r"^export interface (\w+)", path.read_text(), re.M):
        owner_of[name] = path.parent.name
for kind, fields in m.CHANGED_MUTATIONS.items():
    name = pascal(kind)
    path = U + f"{owner_of[name]}/🟦️.ts"
    block = interface_block(path, name)
    changed = block
    if kind == "set-view":
        changed = re.sub(r"\n  hidden\?: [^\n]*", "", changed)
        for field in ("cut_height", "crop", "phase"):
            typed = {"cut_height": "number", "crop": "ViewCrop", "phase": "Phase"}[field]
            changed = re.sub(rf"\n  {field}\?: [^\n]*", f"\n  {field}?: {{ value: {typed} | null }};", changed)
    changed = changed[:-1] + "".join(ts_member(f) for f in fields) + "}"
    sub(path, block, changed)
    ts_import_types(path, type_names(fields), "../../🟦️.ts")
for group, mutations in groups.items():
    path = U + f"{group}/🟦️.ts"
    chunks = [f'export interface {pascal(x["kind"])} {{\n  mutation: "{camel(x["kind"])}";\n' + "".join(ts_member(f) for f in x["fields"]) + "}" for x in mutations]
    append(path, "\n\n".join(chunks))
    ts_import_types(path, set().union(*(type_names(x["fields"]) for x in mutations)), "../../🟦️.ts")
ROOT = U + "🟦️.ts"
union = re.search(r"^export type ModelMutation =\n(?:  \| \w+\n)*?  \| \w+;", read(ROOT), re.M).group(0)
sub(ROOT, union, union[:-1] + "".join(f"\n  | {pascal(x['kind'])}" for x in m.MUTATIONS) + ";")
head = read(ROOT).split("\n", 1)
imports = "".join(f'import type {{ {", ".join(pascal(x["kind"]) for x in mutations)} }} from "./{group}/🟦️.ts";\n' for group, mutations in groups.items())
save(ROOT, head[0] + "\n" + imports + head[1])

# ---- proto
PROTO = U + "🛰️.proto"
text = read(PROTO).replace("optional map<string, google.protobuf.Value>", "map<string, google.protobuf.Value>")
save(PROTO, text)
for kind, fields in m.CHANGED_MUTATIONS.items():
    name = pascal(kind)
    if kind == "set-view":
        body = re.search(r"^message SetView \{\n.*?^\}", read(PROTO), re.S | re.M).group(0)
        sub(PROTO, body, re.sub(r"\n  [^\n]* hidden = \d+;", "", body))
    proto_extend(PROTO, name, proto_fields(fields, proto_next(PROTO, name), assigned_map=True))
chunks = [proto_message(pascal(x["kind"]), x["fields"], assigned_map=True) for x in m.MUTATIONS]
append(PROTO, "\n\n".join(chunks))
text = read(PROTO)
oneof = re.search(r"^  oneof \w+ \{\n(?:    [^\n]*\n)*?(?=  \})", text[text.index("message ModelMutation") :], re.M)
at = text.index("message ModelMutation") + oneof.end()
cases = "".join(f"    {pascal(x['kind'])} {x['kind'].replace('-', '_')} = {m.FIRST_TAG + i};\n" for i, x in enumerate(m.MUTATIONS))
save(PROTO, text[:at] + cases + text[at:])

# ---- GraphQL
GQL = U + "🔗️.graphql"
for kind, fields in m.CHANGED_MUTATIONS.items():
    name = pascal(kind)
    if kind == "set-view":
        body = re.search(r"^type SetView \{\n.*?^\}", read(GQL), re.S | re.M).group(0)
        sub(GQL, body, re.sub(r"\n  hidden: [^\n]*", "", body))
    gql_extend(GQL, f"type {name}", gql_fields([{**f, "kind": "a" if f["kind"] == "a" else "o"} for f in fields], patch=True, assigned="JSON"))
union = re.search(r"^union ModelMutation = [^\n]*", read(GQL), re.M).group(0)
sub(GQL, union, union + "".join(f" | {pascal(x['kind'])}" for x in m.MUTATIONS))
append(GQL, "\n\n".join(gql_block("type", pascal(x["kind"]), x["fields"], assigned="JSON") for x in m.MUTATIONS))
