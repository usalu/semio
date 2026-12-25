"""🪞️ Writes the schema mirrors of the 1223 design into the private copy, always from the pristine base, so reruns are idempotent."""

import importlib.util
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("model", HERE / "schema-mirrors-1223-model.py")
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)

HOME = pathlib.Path.home() / ".frz"
SUBSET = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
BASE = HOME / "features1223-base" / SUBSET
COPY = HOME / "features1223" / SUBSET
ART = "https://json.schemas.assets.semio-tech.com/s/bim/model/artifact.json#/$defs/"
MUTATION_ID = "https://json.schemas.assets.semio-tech.com/s/bim/model/mutation/{}/schema.json"

written = {}


def read(path):
    return written.get(path) or (BASE / path).read_text()


def save(path, text):
    written[path] = text


def sub(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    if found == 0 or (count and found != count):
        raise SystemExit(f"{path}: expected {count} of {old[:90]!r}, found {found}")
    save(path, text.replace(old, new))


def append(path, chunk):
    save(path, read(path).rstrip("\n") + "\n\n" + chunk.strip("\n") + "\n")


def pascal(kind):
    return "".join(part.capitalize() for part in kind.split("-"))


def camel(kind):
    name = pascal(kind)
    return name[0].lower() + name[1:]


def is_list(t):
    return isinstance(t, tuple)


def is_union(t):
    return t in m.UNIONS or t in ("Axis", "RoofShape", "AnnotationHost")


SCALARS = {"str": ("string", "String", "string"), "bool": ("boolean", "Boolean", "bool"), "f64": ("number", "Float", "double"), "u8": ("number", "Int", "uint32"), "u32": ("number", "Int", "uint32"), "i32": ("number", "Int", "int32")}
INTEGER_RANGE = {"u8": (0, 255), "u32": (0, 4294967295), "i32": (-2147483648, 2147483647)}


def ts_type(t):
    if is_list(t):
        return ts_type(t[1]) + "[]"
    return SCALARS[t][0] if t in SCALARS else t


def gql_type(t):
    if is_list(t):
        return f"[{gql_type(t[1])}!]"
    return SCALARS[t][1] if t in SCALARS else t


def proto_type(t):
    return SCALARS[t][2] if t in SCALARS else t


def json_type(f, ref, bounds=True):
    t, b = f["type"], f["b"] if bounds else {}
    array_keys = ("minItems", "maxItems")
    if is_list(t):
        out = {"type": "array", "items": json_type(m.F("", t[1]), ref)}
        out.update({k: v for k, v in b.items() if k in array_keys})
        return out
    if t == "str":
        return {"type": "string", **b}
    if t == "bool":
        return {"type": "boolean"}
    if t == "f64":
        return {"type": "number", **b}
    if t in INTEGER_RANGE:
        low, high = INTEGER_RANGE[t]
        return {"type": "integer", "minimum": b.get("minimum", low), "maximum": b.get("maximum", high)}
    return {"$ref": ref + t}


def json_object(fields, ref, required=None, **extra):
    required = [f["name"] for f in fields if f["kind"] == "r"] if required is None else required
    out = {"type": "object", "additionalProperties": False}
    if required:
        out["required"] = required
    out["properties"] = {f["name"]: json_type(f, ref) for f in fields}
    out.update(extra)
    return out


def json_union(variants, ref):
    return {"oneOf": [{"type": "object", "additionalProperties": False, "required": [name], "properties": {name: json_object(fields, ref)}} for name, fields in variants]}


def guard_bounds(t, b):
    keys = ("minLength", "maxLength", "pattern") if t == "str" else ("minItems", "maxItems") if is_list(t) else ("minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum")
    chosen = {k: v for k, v in b.items() if k in keys}
    if t in INTEGER_RANGE:
        low, high = INTEGER_RANGE[t]
        chosen = {"minimum": low, "maximum": high, **chosen}
    return ", " + json.dumps(chosen) if chosen else ""


def ts_parse(guard, t, value, at, b=None, depth=0):
    """🚪️ A parse expression of `value` at the template-literal position `at`."""
    b = b or {}
    if is_list(t):
        item, index = f"item{depth or ''}", f"index{depth or ''}"
        inner = ts_parse(guard, t[1], item, f"{at}[${{{index}}}]", None, depth + 1)
        return f"{guard}Array({value}, `{at}`{guard_bounds(t, b)}).map(({item}, {index}) => {inner})"
    if t == "str":
        return f"{guard}String({value}, `{at}`{guard_bounds(t, b)})"
    if t == "bool":
        return f"{guard}Boolean({value}, `{at}`)"
    if t == "f64":
        return f"{guard}Number({value}, `{at}`{guard_bounds(t, b)})"
    if t in INTEGER_RANGE:
        return f"{guard}Integer({value}, `{at}`{guard_bounds(t, b)})"
    return f"parse{t}({value}, `{at}`)"


def ts_fields(guard, fields, row, at):
    out = []
    for f in fields:
        value = f'{row}["{f["name"]}"]'
        parsed = ts_parse(guard, f["type"], value, f"{at}.{f['name']}", f["b"])
        out.append(f"{f['name']}: {value} === undefined ? undefined : {parsed}" if f["kind"] in ("o", "d") else f"{f['name']}: {parsed}")
    return out


def names(fields):
    return json.dumps([f["name"] for f in fields]).replace('", "', '", "')


def ts_interface(name, fields):
    body = "".join(f"  {f['name']}{'?' if f['kind'] in ('o', 'd') else ''}: {ts_type(f['type'])};\n" for f in fields)
    return f"export interface {name} {{\n{body}}}"


def ts_record_parser(guard, name, fields):
    body = "".join(f"    {line},\n" for line in ts_fields(guard, fields, "row", "${at}"))
    return (
        f'export function parse{name}(value: unknown, at = "$"): {name} {{\n'
        f"  const row = {guard}Closed({guard}Object(value, at), at, {names(fields)});\n"
        f"  return {{\n{body}  }};\n}}"
    )


def ts_union(name, variants):
    cases = [f"  | {{ {v}: {{ {'; '.join(f['name'] + ('?' if f['kind'] == 'o' else '') + ': ' + ts_type(f['type']) for f in fields)} }} }}" for v, fields in variants]
    return f"export type {name} =\n" + "\n".join(cases) + ";"


def ts_union_parser(guard, name, variants, units=()):
    lines = [f'export function parse{name}(value: unknown, at = "$"): {name} {{']
    for unit in units:
        lines.append(f'  if (value === "{unit}") return "{unit}";')
    lines.append(f"  const row = {guard}Object(value, at);")
    for variant, fields in variants:
        here = f"${{at}}.{variant}"
        lines.append(f'  if (row["{variant}"] !== undefined) {{')
        lines.append(f'    {guard}Closed(row, at, ["{variant}"]);')
        lines.append(f'    const body = {guard}Closed({guard}Object(row["{variant}"], `{here}`), `{here}`, {names(fields)});')
        lines.append(f"    return {{ {variant}: {{ {', '.join(ts_fields(guard, fields, 'body', here))} }} }};")
        lines.append("  }")
    lines.append(f'  return {guard}Reject(at, "value matches no variant");')
    lines.append("}")
    return "\n".join(lines)


def proto_fields(fields, start=1, patch=False, assigned_map=False):
    out = []
    for offset, f in enumerate(fields):
        t, tag = f["type"], start + offset
        if assigned_map and f["kind"] == "a":
            line = f"map<string, google.protobuf.Value> {f['name']}"
        elif is_list(t):
            if patch:
                line = f"optional {list_message(t[1])} {f['name']}"
            else:
                line = f"repeated {list_message(t[1][1]) if is_list(t[1]) else proto_type(t[1])} {f['name']}"
        else:
            optional = patch or f["kind"] in ("o", "n")
            line = f"{'optional ' if optional else ''}{proto_type(t)} {f['name']}"
        out.append(f"  {line} = {tag};")
    return "\n".join(out)


def list_message(item):
    if is_list(item):
        return list_message(item[1]) + "List"
    return {"str": "StringList", "f64": "DoubleList"}.get(item, f"{item}List")


def proto_message(name, fields, **kw):
    return f"message {name} {{\n{proto_fields(fields, **kw)}\n}}"


def proto_union(name, variants):
    out = []
    for variant, fields in variants:
        out.append(proto_message(f"{name}{variant}", fields))
    cases = "\n".join(f"    {name}{v} {v.lower()} = {i};" for i, (v, _) in enumerate(variants, 1))
    out.append(f"message {name} {{\n  oneof variant {{\n{cases}\n  }}\n}}")
    return "\n\n".join(out)


def proto_next(path, message):
    body = re.search(rf"^message {message} \{{\n(.*?)^\}}", read(path), re.S | re.M).group(1)
    return max(int(n) for n in re.findall(r"= (\d+);", body)) + 1


def proto_extend(path, message, lines):
    text = read(path)
    match = re.search(rf"^message {message} \{{\n.*?(?=^\}})", text, re.S | re.M)
    save(path, text[: match.end()] + lines + "\n" + text[match.end() :])


def gql_fields(fields, patch=False, assigned=None):
    out = []
    for f in fields:
        if assigned and f["kind"] == "a":
            out.append(f"  {f['name']}: {assigned}")
        else:
            required = not patch and f["kind"] in ("r", "v")
            out.append(f"  {f['name']}: {gql_type(f['type'])}{'!' if required else ''}")
    return "\n".join(out)


def gql_block(keyword, name, fields, **kw):
    return f"{keyword} {name} {{\n{gql_fields(fields, **kw)}\n}}"


def gql_union(name, variants):
    out = [gql_block("type", f"{name}{v}", fields) for v, fields in variants]
    out.append(f"type {name} {{\n" + "\n".join(f"  {v}: {name}{v}" for v, _ in variants) + "\n}")
    return "\n\n".join(out)


def gql_extend(path, block, lines):
    text = read(path)
    match = re.search(rf"^{block} \{{\n.*?(?=^\}})", text, re.S | re.M)
    if not match:
        raise SystemExit(f"{path}: no block {block}")
    save(path, text[: match.end()] + lines + "\n" + text[match.end() :])


GQL_UNIT = {"RoofShape": ["Flat"], "CurtainPanel": ["Glass", "Empty"], "StairFlight": ["Straight"], "Infill": ["None"]}


def repair_graphql_unions(path):
    """🩹️ Replaces the `[object Object]` field names earlier generation left in data-enum types with the variant names."""
    lines, owner, units = read(path).split("\n"), None, []
    for i, line in enumerate(lines):
        opened = re.match(r"type (\w+) \{$", line)
        if opened:
            owner, units = opened.group(1), list(GQL_UNIT.get(opened.group(1), []))
        if "[object Object]" in line:
            target = line.split(": ")[1].rstrip("!")
            variant = units.pop(0) if target == "Boolean" else target.removeprefix(owner)
            lines[i] = f"  {variant}: {target}"
    save(path, "\n".join(lines))


def load_json(path):
    return json.loads(read(path))


def save_json(path, data):
    save(path, json.dumps(data, indent=2, ensure_ascii=False) + "\n")


exec((HERE / "schema-mirrors-1223-artifact.py").read_text())
exec((HERE / "schema-mirrors-1223-diff.py").read_text())
exec((HERE / "schema-mirrors-1223-mutations.py").read_text())
exec((HERE / "schema-mirrors-1223-sqlite.py").read_text())

changed = [p for p, text in written.items() if (COPY / p).exists() and (COPY / p).read_text() != text and not ((BASE / p).exists() and (COPY / p).read_text() == (BASE / p).read_text())]
if changed and "--force" not in sys.argv:
    raise SystemExit(f"refusing to overwrite {len(changed)} mirror(s) edited since they were written (--force to discard the edits): {changed[:5]}")
for path, text in written.items():
    target = COPY / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)
print(len(written), "files written")
