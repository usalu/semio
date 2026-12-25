S = "🧬️schema/"
SNAP = "🧬️schema/📸️snapshot/"
LOCAL = "#/$defs/"
A_GUARD = "bimModelArtifactGuard"
S_GUARD = "bimModelSnapshotGuard"
NEW_ENUMS = m.ENUMS
NEW_TYPES = {**m.VALUES, **m.RECORDS}

# ---- artifact JSON
data = load_json(S + "🔣️.json")
defs = data["$defs"]
for name, members in NEW_ENUMS.items():
    defs[name] = {"enum": members}
for name, members in m.ADDED_MEMBERS.items():
    defs[name]["enum"] += members
for name, fields in NEW_TYPES.items():
    defs[name] = json_object(fields, LOCAL, **({"minProperties": 1} if name == "GraphicOverride" else {}))
for name, variants in m.UNIONS.items():
    defs[name] = json_union(variants, LOCAL)
defs["RoofShape"]["oneOf"] += json_union(m.NEW_ROOF_SHAPES, LOCAL)["oneOf"]
for name, fields in m.ADDED_FIELDS.items():
    for f in fields:
        defs[name]["properties"][f["name"]] = json_type(f, LOCAL)
        if f["kind"] == "r":
            defs[name]["required"].append(f["name"])
for name, fields in m.REMOVED_FIELDS.items():
    for field in fields:
        del defs[name]["properties"][field]
for key, record, _ in m.MAPS:
    data["properties"][key] = {"type": "object", "additionalProperties": {"$ref": LOCAL + record}, "x-semio-state": "artifact"}
save_json(S + "🔣️.json", data)

data = load_json(SNAP + "🔣️.json")
for key, record, _ in m.MAPS:
    data["properties"][key] = {"type": "object", "additionalProperties": {"$ref": ART + record}, "x-semio-state": "artifact"}
save_json(SNAP + "🔣️.json", data)

# ---- artifact TypeScript
TS = S + "🟦️.ts"


def interface_block(path, name):
    return re.search(rf"^export interface {name} \{{\n.*?^\}}", read(path), re.S | re.M).group(0)


def parser_block(path, name):
    return re.search(rf"^export function parse{name}\(.*?^\}}", read(path), re.S | re.M).group(0)


for name, members in m.ADDED_MEMBERS.items():
    line = re.search(rf"^export type {name} = (.*);$", read(TS), re.M).group(0)
    sub(TS, line, line[:-1] + "".join(f' | "{v}"' for v in members) + ";")
    body = parser_block(TS, name)
    sub(TS, body, body.replace("] as const", "".join(f', "{v}"' for v in members) + "] as const"))

for name, fields in m.ADDED_FIELDS.items():
    removed = m.REMOVED_FIELDS.get(name, [])
    block = interface_block(TS, name)
    changed = block
    for field in removed:
        changed = re.sub(rf"\n  {field}\??: [^\n]*", "", changed)
    changed = changed[:-1] + "".join(f"  {f['name']}{'?' if f['kind'] in ('o', 'd') else ''}: {ts_type(f['type'])};\n" for f in fields) + "}"
    sub(TS, block, changed)
    block = parser_block(TS, name)
    changed = block
    for field in removed:
        changed = re.sub(rf'\n    {field}: [^\n]*', "", changed).replace(f'"{field}", ', "")
    closed = re.search(r'at, \[("[^\]]*")\]\);', changed)
    changed = changed[: closed.end(1)] + "".join(f', "{f["name"]}"' for f in fields) + changed[closed.end(1) :]
    lines = "".join(f"    {line},\n" for line in ts_fields(A_GUARD, fields, "row", "${at}"))
    changed = changed.replace("\n  };\n}", "\n" + lines + "  };\n}")
    sub(TS, block, changed)

line = re.search(r"^export type RoofShape =\n.*?;$", read(TS), re.S | re.M).group(0)
sub(TS, line, line[:-1] + "\n" + ts_union("X", m.NEW_ROOF_SHAPES).split("\n", 1)[1])
body = parser_block(TS, "RoofShape")
branches = []
for variant, fields in m.NEW_ROOF_SHAPES:
    here = f"${{at}}.{variant}"
    branches.append(
        f'  if (typeof value === "object" && value !== null && "{variant}" in value) {{\n'
        f'    const row = {A_GUARD}Closed({A_GUARD}Object(value, at), at, ["{variant}"]);\n'
        f'    const body = {A_GUARD}Closed({A_GUARD}Object(row["{variant}"], `{here}`), `{here}`, {names(fields)});\n'
        f"    return {{ {variant}: {{ {', '.join(ts_fields(A_GUARD, fields, 'body', here))} }} }};\n"
        "  }\n"
    )
sub(TS, body, body.replace("{\n", "{\n" + "".join(branches), 1))

chunks = []
for name, members in NEW_ENUMS.items():
    literal = ", ".join(f'"{v}"' for v in members)
    chunks.append(f"export type {name} = " + " | ".join(f'"{v}"' for v in members) + ";")
    chunks.append(f'export function parse{name}(value: unknown, at = "$"): {name} {{\n  return {A_GUARD}Member(value, `${{at}}`, [{literal}] as const);\n}}')
for name, variants in m.UNIONS.items():
    chunks.append(ts_union(name, variants))
    chunks.append(ts_union_parser(A_GUARD, name, variants))
for name, fields in NEW_TYPES.items():
    chunks.append(ts_interface(name, fields))
    chunks.append(ts_record_parser(A_GUARD, name, fields))
append(TS, "\n\n".join(chunks))


def ts_maps(path, interface, parser_name, guard):
    block = interface_block(path, interface)
    lines = "".join(f"  /** {emoji} @state artifact */\n  {key}?: Record<string, {record}>;\n" for key, record, emoji in m.MAPS)
    sub(path, block, block[:-1] + lines + "}")
    block = parser_block(path, parser_name)
    closed = re.search(r'at, \[("[^\]]*")\]\);', block)
    changed = block[: closed.end(1)] + "".join(f', "{key}"' for key, _, _ in m.MAPS) + block[closed.end(1) :]
    parsers = "".join(
        f'    {key}: row["{key}"] === undefined ? undefined : Object.fromEntries(Object.entries({guard}Object(row["{key}"], `${{at}}.{key}`)).map(([key0, value0]) => [key0, parse{record}(value0, `${{at}}.{key}.${{key0}}`)])),\n'
        for key, record, _ in m.MAPS
    )
    sub(path, block, changed.replace("\n  };\n}", "\n" + parsers + "  };\n}"))


ts_maps(TS, "ModelArtifact", "ModelArtifact", A_GUARD)
ts_maps(SNAP + "🟦️.ts", "ModelSnapshot", "ModelSnapshot", S_GUARD)
new_records = [record for _, record, _ in m.MAPS if record != "ElementMembership"]
head = read(SNAP + "🟦️.ts").split("\n", 1)
save(
    SNAP + "🟦️.ts",
    head[0]
    + f'\nimport {{ {", ".join("parse" + r for r in new_records)} }} from "../🟦️.ts";\n'
    + f'import type {{ {", ".join(new_records)} }} from "../🟦️.ts";\n'
    + head[1],
)

# ---- artifact proto
PROTO = S + "🛰️.proto"


def proto_enum_extend(name, members):
    text = read(PROTO)
    match = re.search(rf"^enum {name} \{{\n.*?(?=^\}})", text, re.S | re.M)
    start = max(int(n) for n in re.findall(r"= (\d+);", match.group(0))) + 1
    lines = "".join(f"  {name.upper()}_{v.upper()} = {start + i};\n" for i, v in enumerate(members))
    save(PROTO, text[: match.end()] + lines + text[match.end() :])


for name, members in m.ADDED_MEMBERS.items():
    proto_enum_extend(name, members)
for name, fields in m.ADDED_FIELDS.items():
    if m.REMOVED_FIELDS.get(name):
        for field in m.REMOVED_FIELDS[name]:
            text = read(PROTO)
            body = re.search(rf"^message {name} \{{\n.*?^\}}", text, re.S | re.M).group(0)
            sub(PROTO, body, re.sub(rf"\n  [^\n]* {field} = \d+;", "", body))
    proto_extend(PROTO, name, proto_fields(fields, proto_next(PROTO, name)))
start = proto_next(PROTO, "RoofShape") if False else 6
for offset, (variant, _) in enumerate(m.NEW_ROOF_SHAPES):
    sub(PROTO, "    RoofShapeMansard mansard = 5;\n", f"    RoofShapeMansard mansard = 5;\n", 1)
cases = "".join(f"    RoofShape{v} {v.lower()} = {start + i};\n" for i, (v, _) in enumerate(m.NEW_ROOF_SHAPES))
sub(PROTO, "    RoofShapeMansard mansard = 5;\n", "    RoofShapeMansard mansard = 5;\n" + cases)
sub(PROTO, "message RoofShape {", "\n\n".join(proto_message(f"RoofShape{v}", f) for v, f in m.NEW_ROOF_SHAPES) + "\n\nmessage RoofShape {")
view_list = "message ViewCategoryList {\n  repeated ViewCategory items = 1;\n}\n"
sub(PROTO, view_list, "")
proto_extend(PROTO, "ModelArtifact", "\n".join(f"  map<string, {record}> {key} = {m.FIRST_TAG + i};" for i, (key, record, _) in enumerate(m.MAPS)))
chunks = []
for name, members in NEW_ENUMS.items():
    lines = "".join(f"  {name.upper()}_{v.upper()} = {i};\n" for i, v in enumerate(["UNSPECIFIED", *members]))
    chunks.append(f"enum {name} {{\n{lines}}}")
for name, variants in m.UNIONS.items():
    chunks.append(proto_union(name, variants))
for name, fields in NEW_TYPES.items():
    chunks.append(proto_message(name, fields))
chunks.append(proto_message("ElementMembership", [m.F("target", "str")]))
for item in ("DetailParameter", "RoofEdge"):
    chunks.append(f"message {item}List {{\n  repeated {item} items = 1;\n}}")
append(PROTO, "\n\n".join(chunks))
proto_extend(SNAP + "🛰️.proto", "ModelSnapshot", "\n".join(f"  map<string, artifact.{record}> {key} = {m.FIRST_TAG + i};" for i, (key, record, _) in enumerate(m.MAPS)))

# ---- artifact GraphQL
GQL = S + "🔗️.graphql"
repair_graphql_unions(GQL)
for name, members in m.ADDED_MEMBERS.items():
    gql_extend(GQL, f"enum {name}", "".join(f"  {v}\n" for v in members).rstrip("\n"))
for name, fields in m.ADDED_FIELDS.items():
    for field in m.REMOVED_FIELDS.get(name, []):
        body = re.search(rf"^type {name} \{{\n.*?^\}}", read(GQL), re.S | re.M).group(0)
        sub(GQL, body, re.sub(rf"\n  {field}: [^\n]*", "", body))
    gql_extend(GQL, f"type {name}", gql_fields(fields))
gql_extend(GQL, "type RoofShape", "\n".join(f"  {v}: RoofShape{v}" for v, _ in m.NEW_ROOF_SHAPES))
rows = "\n".join(f"  {key}: [{record}Row!]! @state(class: ARTIFACT)" for key, record, _ in m.MAPS)
gql_extend(GQL, "type ModelArtifact", rows)
gql_extend(SNAP + "🔗️.graphql", "type ModelSnapshot", rows)
chunks = [f"enum {name} {{\n" + "".join(f"  {v}\n" for v in members) + "}" for name, members in NEW_ENUMS.items()]
chunks += [gql_block("type", f"RoofShape{v}", f) for v, f in m.NEW_ROOF_SHAPES]
chunks += [gql_union(name, variants) for name, variants in m.UNIONS.items()]
chunks += [gql_block("type", name, fields) for name, fields in NEW_TYPES.items()]
chunks.append(gql_block("type", "ElementMembership", [m.F("target", "str")]))
chunks += [f"type {record}Row {{\n  id: String!\n  value: {record}!\n}}" for record in dict.fromkeys(r for _, r, _ in m.MAPS)]
append(GQL, "\n\n".join(chunks))
