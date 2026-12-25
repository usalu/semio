D = "🧬️schema/🔺️diff/"
D_GUARD = "bimModelDiffGuard"


def patch_fields(fields):
    return [m.F(f["name"], f["type"], "a" if f["kind"] in ("o", "a") else "o", **f["b"]) for f in fields]


DIFFED = [(key, record) for key, record, _ in m.MAPS]
NEW_PATCHED = [r for r in dict.fromkeys(record for _, record in DIFFED) if r != "ElementMembership"]


def json_assigned(f, ref):
    return {"type": "object", "additionalProperties": False, "required": ["value"], "properties": {"value": {"anyOf": [json_type(f, ref, False), {"type": "null"}]}}}


def json_patch(fields):
    return {"type": "object", "additionalProperties": False, "properties": {f["name"]: json_assigned(f, ART) if f["kind"] == "a" else json_type(f, ART, False) for f in patch_fields(fields)}}


def json_entry(record):
    def case(entry, ref):
        out = {"type": "object", "additionalProperties": False, "required": ["entry", "value"] if ref else ["entry"], "properties": {"entry": {"const": entry}}}
        if ref:
            out["properties"]["value"] = {"$ref": ref}
        return out

    return {"oneOf": [case("Created", ART + record), case("Deleted", None), case("Replaced", ART + record), case("Patched", f"#/$defs/{record}Patch")]}


# ---- JSON
data = load_json(D + "🔣️.json")
defs = data["$defs"]
for record in NEW_PATCHED:
    defs[f"{record}Patch"] = json_patch(m.PATCHES[record])
    defs[f"{record}Entry"] = json_entry(record)
for name in m.PATCHED_CHANGES:
    props = defs[f"{name}Patch"]["properties"]
    for field in m.REMOVED_FIELDS.get(name, []):
        del props[field]
    props.update(json_patch(m.ADDED_FIELDS[name])["properties"])
for key, record in DIFFED:
    data["properties"][key] = {"type": "object", "additionalProperties": {"$ref": f"#/$defs/{record}Entry"}}
save_json(D + "🔣️.json", data)

# ---- TypeScript
TS = D + "🟦️.ts"


def ts_patch_type(f):
    return f"Assigned<{ts_type(f['type'])} | null>" if f["kind"] == "a" else ts_type(f["type"])


def ts_patch_parsers(fields, row, at):
    out = []
    for f in patch_fields(fields):
        key, here = f["name"], f"{at}.{f['name']}"
        value = f'{row}["{key}"]'
        if f["kind"] == "a":
            inner = ts_parse(D_GUARD, f["type"], 'row0["value"]', f"{here}.value")
            parsed = f'((row0) => ({{ value: (row0["value"] === null ? null : {inner}) }}))({D_GUARD}Closed({D_GUARD}Object({value}, `{here}`), `{here}`, ["value"]))'
        else:
            parsed = ts_parse(D_GUARD, f["type"], value, here)
        out.append(f"    {key}: {value} === undefined ? undefined : {parsed},\n")
    return "".join(out)


def ts_entry_parser(record):
    g = D_GUARD
    cases = "".join(
        f'case "{entry}": {g}Closed(row0, `${{at}}`, ["entry", "value"]); return {{ entry: "{entry}", value: parse{kind}(row0["value"], `${{at}}.value`) }}; '
        for entry, kind in (("Created", record), ("Replaced", record), ("Patched", f"{record}Patch"))
    )
    deleted = f'case "Deleted": {g}Closed(row0, `${{at}}`, ["entry"]); return {{ entry: "Deleted" }}; '
    return (
        f'export function parse{record}Entry(value: unknown, at = "$"): {record}Entry {{\n'
        f'  return ((row0) => {{ switch ({g}Member(row0["entry"], `${{at}}.entry`, ["Created", "Deleted", "Replaced", "Patched"] as const)) {{ {cases}{deleted}}} }})({g}Object(value, `${{at}}`));\n}}'
    )


for name in m.PATCHED_CHANGES:
    removed = m.REMOVED_FIELDS.get(name, [])
    block = interface_block(TS, f"{name}Patch")
    changed = block
    for field in removed:
        changed = re.sub(rf"\n  {field}\??: [^\n]*", "", changed)
    changed = changed[:-1] + "".join(f"  {f['name']}?: {ts_patch_type(f)};\n" for f in patch_fields(m.ADDED_FIELDS[name])) + "}"
    sub(TS, block, changed)
    block = parser_block(TS, f"{name}Patch")
    changed = block
    for field in removed:
        changed = re.sub(rf"\n    {field}: [^\n]*", "", changed).replace(f'"{field}", ', "")
    closed = re.search(r'at, \[("[^\]]*")\]\);', changed)
    changed = changed[: closed.end(1)] + "".join(f', "{f["name"]}"' for f in m.ADDED_FIELDS[name]) + changed[closed.end(1) :]
    sub(TS, block, changed.replace("\n  };\n}", "\n" + ts_patch_parsers(m.ADDED_FIELDS[name], "row", "${at}") + "  };\n}"))

block = interface_block(TS, "ModelDiff") if False else re.search(r"^export interface ModelDiff \{\n  option_groups.*?^\}", read(TS), re.S | re.M).group(0)
sub(TS, block, block[:-1] + "".join(f"  {key}?: Record<string, {record}Entry>;\n" for key, record in DIFFED) + "}")
block = parser_block(TS, "ModelDiff")
closed = re.search(r'at, \[("[^\]]*")\]\);', block)
changed = block[: closed.end(1)] + "".join(f', "{key}"' for key, _ in DIFFED) + block[closed.end(1) :]
parsers = "".join(
    f'    {key}: row["{key}"] === undefined ? undefined : Object.fromEntries(Object.entries({D_GUARD}Object(row["{key}"], `${{at}}.{key}`)).map(([key0, value0]) => [key0, parse{record}Entry(value0, `${{at}}.{key}.${{key0}}`)])),\n'
    for key, record in DIFFED
)
sub(TS, block, changed.replace("\n  };\n}", "\n" + parsers + "  };\n}"))

chunks = []
for record in NEW_PATCHED:
    fields = patch_fields(m.PATCHES[record])
    body = "".join(f"  {f['name']}?: {ts_patch_type(f)};\n" for f in fields)
    chunks.append(f"export interface {record}Patch {{\n{body}}}")
    chunks.append(
        f'export function parse{record}Patch(value: unknown, at = "$"): {record}Patch {{\n'
        f"  const row = {D_GUARD}Closed({D_GUARD}Object(value, at), at, {names(fields)});\n"
        f'  return {{\n{ts_patch_parsers(m.PATCHES[record], "row", "${at}")}  }};\n}}'
    )
    chunks.append(f'export type {record}Entry = {{ entry: "Created"; value: {record} }} | {{ entry: "Deleted" }} | {{ entry: "Replaced"; value: {record} }} | {{ entry: "Patched"; value: {record}Patch }};')
    chunks.append(ts_entry_parser(record))
append(TS, "\n\n".join(chunks))

used = set(NEW_PATCHED)
for fields in [*m.PATCHES.values(), *(m.ADDED_FIELDS[n] for n in m.PATCHED_CHANGES)]:
    for f in fields:
        t = f["type"]
        while is_list(t):
            t = t[1]
        if t not in SCALARS:
            used.add(t)
existing = read(TS)
values = [u for u in sorted(used) if not re.search(rf"\bparse{u}\b", existing.split("export ", 1)[0])]
types = [u for u in sorted(used) if not re.search(rf"^import type .*\b{u}\b", existing, re.M)]
head = existing.split("\n", 1)
save(TS, head[0] + f'\nimport {{ {", ".join("parse" + u for u in values)} }} from "../🟦️.ts";\nimport type {{ {", ".join(types)} }} from "../🟦️.ts";\n' + head[1])

# ---- proto
PROTO = D + "🛰️.proto"
for name in m.PATCHED_CHANGES:
    body = re.search(rf"^message {name}Patch \{{\n.*?^\}}", read(PROTO), re.S | re.M).group(0)
    changed = body
    for field in m.REMOVED_FIELDS.get(name, []):
        changed = re.sub(rf"\n  [^\n]* {field} = \d+;", "", changed)
    sub(PROTO, body, changed)
    proto_extend(PROTO, f"{name}Patch", proto_fields(patch_fields(m.ADDED_FIELDS[name]), proto_next(PROTO, f"{name}Patch"), patch=True))
sub(PROTO, "message ViewCategoryList {\n  repeated ViewCategory items = 1;\n}\n", "")
proto_extend(PROTO, "ModelDiff", "\n".join(f"  map<string, {record}Entry> {key} = {m.FIRST_TAG + i};" for i, (key, record) in enumerate(DIFFED)))
chunks = []
for record in NEW_PATCHED:
    chunks.append(proto_message(f"{record}Patch", patch_fields(m.PATCHES[record]), patch=True))
    chunks.append(f"message {record}Entry {{\n  EntryKind entry = 1;\n  optional {record} record = 2;\n  optional {record}Patch patch = 3;\n}}")
chunks.append("message ElementMembershipPatch {\n  optional string target = 1;\n}")
chunks.append("message ElementMembershipEntry {\n  EntryKind entry = 1;\n  optional ElementMembership record = 2;\n  optional ElementMembershipPatch patch = 3;\n}")
for item in ("DetailParameter", "RoofEdge"):
    chunks.append(f"message {item}List {{\n  repeated {item} items = 1;\n}}")
present = set(re.findall(r"^message (\w+List) ", read(PROTO), re.M))
wanted = set()
for record in NEW_PATCHED:
    wanted |= {list_message(f["type"][1]) for f in m.PATCHES[record] if is_list(f["type"])}
wanted |= {list_message(f["type"][1]) for n in m.PATCHED_CHANGES for f in m.ADDED_FIELDS[n] if is_list(f["type"])}
for name in sorted(wanted - present - {"DetailParameterList", "RoofEdgeList"}):
    chunks.append(f"message {name} {{\n  repeated {name.removesuffix('List')} items = 1;\n}}")
append(PROTO, "\n\n".join(chunks))

# ---- GraphQL
GQL = D + "🔗️.graphql"
for name in m.PATCHED_CHANGES:
    for field in m.REMOVED_FIELDS.get(name, []):
        body = re.search(rf"^type {name}Patch \{{\n.*?^\}}", read(GQL), re.S | re.M).group(0)
        sub(GQL, body, re.sub(rf"\n  {field}: [^\n]*", "", body))
    gql_extend(GQL, f"type {name}Patch", gql_fields(patch_fields(m.ADDED_FIELDS[name]), patch=True))
gql_extend(GQL, "type ModelDiff", "\n".join(f"  {key}: [{record}Entry!]" for key, record in DIFFED))
chunks = []
membership = [m.F("target", "str")]
for record in dict.fromkeys(record for _, record in DIFFED):
    fields = membership if record == "ElementMembership" else patch_fields(m.PATCHES[record])
    chunks.append(gql_block("type", f"{record}Patch", fields, patch=True))
    chunks.append(f"type {record}Entry {{\n  id: String!\n  entry: EntryKind!\n  created: {record}\n  patch: {record}Patch\n}}")
append(GQL, "\n\n".join(chunks))
