"""🧬️ One spec for the DWG entity bodies added by the codec lane; writes the Rust model and every schema surface."""
import json, pathlib, re, sys

ROOT = pathlib.Path(sys.argv[1])
MODEL = ROOT / "🧬️schema/📸️snapshot/📦️objects/📐️entities/🦀️.rs"

ENUMS = {
    "DwgOpaqueReason": ["UnknownClass", "UnsupportedContent", "Damaged"],
    "DwgHatchEdgeKind": ["Line", "CircularArc", "EllipticalArc", "Spline"],
}
COMMON = ("common", "DwgEntityCommon")
P = "Vec<f64>"
TEXT = [("elevation", "f64"), ("insertion", P), ("alignment", "Option<Vec<f64>>"), ("extrusion", P), ("thickness", "f64"), ("oblique_angle", "f64"), ("rotation", "f64"), ("height", "f64"), ("width_factor", "f64"), ("value", "String"), ("generation", "u16"), ("horizontal_alignment", "u16"), ("vertical_alignment", "u16"), ("style_handle", "u64")]
DIM = ("dimension", "DwgDimensionEntityCommon")
STRUCTS = {
    "DwgOpaqueRecord": [("reason", "DwgOpaqueReason"), ("detail", "String"), ("verbatim", "bool"), ("data", "Vec<u8>"), ("data_bits", "u64"), ("strings", "Vec<u8>"), ("string_bits", "u64"), ("handles", "Vec<u8>"), ("handle_bits", "u64")],
    "DwgOpaqueEntity": [COMMON, ("graphic", "Vec<u8>"), ("record", "DwgOpaqueRecord")],
    "DwgMTextEntity": [COMMON, ("insertion", P), ("extrusion", P), ("x_axis_direction", P), ("rectangle_width", "f64"), ("rectangle_height", "f64"), ("height", "f64"), ("attachment", "u16"), ("drawing_direction", "u16"), ("extents_height", "f64"), ("extents_width", "f64"), ("value", "String"), ("style_handle", "u64"), ("line_spacing_style", "u16"), ("line_spacing_factor", "f64"), ("reserved_flag", "bool"), ("background_flags", "u32"), ("background", "Option<DwgMTextBackground>")],
    "DwgMTextBackground": [("scale", "f64"), ("color", "DwgHatchColor"), ("transparency", "u32")],
    "DwgHatchColor": [("index", "u16"), ("rgb", "u32"), ("name", "Option<String>"), ("book_name", "Option<String>")],
    "DwgHatchGradientColor": [("position", "f64"), ("color", "DwgHatchColor")],
    "DwgHatchGradient": [("enabled", "u32"), ("reserved", "u32"), ("angle", "f64"), ("shift", "f64"), ("single_color", "u32"), ("tint", "f64"), ("colors", "Vec<DwgHatchGradientColor>"), ("name", "String")],
    "DwgHatchEdge": [("kind", "DwgHatchEdgeKind"), ("points", P), ("radius", "f64"), ("axis_ratio", "f64"), ("start_angle", "f64"), ("end_angle", "f64"), ("counter_clockwise", "bool"), ("degree", "u32"), ("rational", "bool"), ("periodic", "bool"), ("knots", P), ("control_points", P), ("weights", P), ("fit_points", P), ("tangents", P)],
    "DwgHatchVertex": [("point", P), ("bulge", "f64")],
    "DwgHatchPath": [("flags", "u32"), ("edges", "Vec<DwgHatchEdge>"), ("closed", "bool"), ("has_bulges", "bool"), ("vertices", "Vec<DwgHatchVertex>"), ("boundary_handles", "Vec<u64>")],
    "DwgHatchPatternLine": [("angle", "f64"), ("base", P), ("offset", P), ("dashes", P)],
    "DwgHatchEntity": [COMMON, ("gradient", "DwgHatchGradient"), ("elevation", "f64"), ("extrusion", P), ("pattern_name", "String"), ("solid", "bool"), ("associative", "bool"), ("paths", "Vec<DwgHatchPath>"), ("style", "u16"), ("pattern_type", "u16"), ("pattern_angle", "f64"), ("pattern_scale", "f64"), ("pattern_double", "bool"), ("pattern_lines", "Vec<DwgHatchPatternLine>"), ("pixel_size", "f64"), ("seeds", P)],
    "DwgSolidEntity": [COMMON, ("thickness", "f64"), ("elevation", "f64"), ("corners", P), ("extrusion", P)],
    "DwgPolyline2dEntity": [COMMON, ("flags", "u16"), ("curve_type", "u16"), ("start_width", "f64"), ("end_width", "f64"), ("thickness", "f64"), ("elevation", "f64"), ("extrusion", P), ("vertex_handles", "Vec<u64>"), ("sequence_end_handle", "u64")],
    "DwgVertex2dEntity": [COMMON, ("flags", "u8"), ("point", P), ("start_width", "f64"), ("end_width", "f64"), ("bulge", "f64"), ("vertex_id", "u32"), ("tangent", "f64")],
    "DwgAttributeEntity": [COMMON] + TEXT + [("tag", "String"), ("field_length", "u16"), ("flags", "u8"), ("lock_position", "bool"), ("prompt", "String")],
    "DwgAlignedDimensionEntity": [DIM, ("extension_line_1", P), ("extension_line_2", P), ("definition_point", P), ("oblique_angle", "f64")],
    "DwgAngular3PointDimensionEntity": [DIM, ("definition_point", P), ("extension_line_1", P), ("extension_line_2", P), ("vertex", P)],
    "DwgAngular2LineDimensionEntity": [DIM, ("arc_point", P), ("line_1_start", P), ("line_1_end", P), ("line_2_start", P), ("definition_point", P)],
    "DwgRadialDimensionEntity": [DIM, ("definition_point", P), ("chord_point", P), ("leader_length", "f64")],
    "DwgOrdinateDimensionEntity": [DIM, ("definition_point", P), ("feature_location", P), ("leader_endpoint", P), ("flags", "u8")],
    "DwgLeaderEntity": [COMMON, ("annotation_type", "u16"), ("path_type", "u16"), ("points", P), ("origin", P), ("extrusion", P), ("x_direction", P), ("block_offset", P), ("annotation_offset", P), ("hookline_same_direction", "bool"), ("arrowhead", "bool"), ("reserved_bits", "Vec<u8>"), ("reserved_short", "u16"), ("annotation_handle", "Option<u64>"), ("dimension_style_handle", "u64")],
    "DwgRayEntity": [COMMON, ("point", P), ("direction", P)],
    "DwgMInsertEntity": [("insert", "DwgInsertEntity"), ("columns", "u16"), ("rows", "u16"), ("column_spacing", "f64"), ("row_spacing", "f64")],
}
VARIANTS = [
    ("MText", "DwgMTextEntity", "MTEXT"), ("Hatch", "DwgHatchEntity", "HATCH"), ("Solid", "DwgSolidEntity", "SOLID"), ("Trace", "DwgSolidEntity", "TRACE"),
    ("Polyline2d", "DwgPolyline2dEntity", "POLYLINE_2D"), ("Vertex2d", "DwgVertex2dEntity", "VERTEX_2D"), ("Attribute", "DwgAttributeEntity", "ATTRIB"), ("AttributeDefinition", "DwgAttributeEntity", "ATTDEF"),
    ("DimensionAligned", "DwgAlignedDimensionEntity", "DIMENSION_ALIGNED"), ("DimensionAngular3Point", "DwgAngular3PointDimensionEntity", "DIMENSION_ANG3PT"), ("DimensionAngular2Line", "DwgAngular2LineDimensionEntity", "DIMENSION_ANG2LN"),
    ("DimensionRadius", "DwgRadialDimensionEntity", "DIMENSION_RADIUS"), ("DimensionDiameter", "DwgRadialDimensionEntity", "DIMENSION_DIAMETER"), ("DimensionOrdinate", "DwgOrdinateDimensionEntity", "DIMENSION_ORDINATE"),
    ("Leader", "DwgLeaderEntity", "LEADER"), ("Ray", "DwgRayEntity", "RAY"), ("XLine", "DwgRayEntity", "XLINE"), ("MInsert", "DwgMInsertEntity", "MINSERT"), ("Opaque", "DwgOpaqueEntity", "OPAQUE"),
]

def snake(name):
    return {"MText": "mtext", "XLine": "xline", "MInsert": "minsert"}.get(name) or re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()

def camel(name):
    head, *tail = name.split("_")
    return head + "".join(part.title() for part in tail)

def tag(variant):
    return variant[0].lower() + variant[1:]

DERIVES = "semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone"

def rust_model():
    out = []
    for name, values in ENUMS.items():
        out.append(f"#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslScalar, {DERIVES})]\n#[canonical_json(owner = semio_framework_pack_json)]\n#[value(rename_all = \"camelCase\")]\npub enum {name} {{\n    #[default]\n" + "".join(f"    {value},\n" for value in values) + "}")
    for name, fields in STRUCTS.items():
        body = "".join(("    #[value(default)]\n" if kind.startswith(("Option<", "Vec<")) else "") + f"    pub {field}: {kind},\n" for field, kind in fields)
        out.append(f"#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, {DERIVES})]\n#[canonical_json(owner = semio_framework_pack_json)]\n#[value(rename_all = \"camelCase\")]\npub struct {name} {{\n{body}}}")
    return "\n".join(out) + "\n"

def patch_model():
    text = MODEL.read_text()
    if "DwgMTextEntity" in text:
        return
    text = text.replace("pub enum DwgEntityBody {", "pub enum DwgEntityBody {", 1)
    start = text.rindex("#[derive", 0, text.index("pub enum DwgEntityBody {"))
    text = text[:start] + rust_model() + text[start:]
    base = 19
    text = text.replace("    SequenceEnd(DwgSequenceEndEntity),\n}", "    SequenceEnd(DwgSequenceEndEntity),\n" + "".join(f"    {v}({s}),\n" for v, s, _ in VARIANTS) + "}", 1)
    def place(variant):
        if variant.startswith("Dimension"):
            return "value.dimension.common"
        return "value.insert.common" if variant == "MInsert" else "value.common"
    text = text.replace("            Self::SequenceEnd(value) => &mut value.common,\n", "            Self::SequenceEnd(value) => &mut value.common,\n" + "".join(f"            Self::{v}(value) => &mut {place(v)},\n" for v, _, _ in VARIANTS))
    common = "    /// 🧬️ The common entity data every body carries.\n    pub fn common(&self) -> &DwgEntityCommon {\n        match self {\n" + "".join(f"            Self::{v}(value) => &value.common,\n" for v in ["Line", "Arc", "LwPolyline", "BlockBegin", "BlockEnd", "Insert"]) + "            Self::DimensionLinear(value) => &value.dimension.common,\n" + "".join(f"            Self::{v}(value) => &value.common,\n" for v in ["Viewport", "Point", "Circle", "Ellipse", "Text", "Spline", "Face3d", "Polyline3d", "PolyfaceMesh", "Vertex", "PolyfaceFace", "SequenceEnd"]) + "".join(f"            Self::{v}(value) => &{place(v)},\n" for v, _, _ in VARIANTS) + "        }\n    }\n"
    text = text.replace("    pub fn common_mut(", common.replace("    pub fn common(&self)", "    pub fn common(&self)", 1) + "    /// ✏️ The common entity data, mutably.\n    pub fn common_mut(", 1)
    enum_list = "".join(f", (\"{tag(v)}\", {base + i})" for i, (v, _, _) in enumerate(VARIANTS))
    text = text.replace('("sequenceEnd", 18)];', '("sequenceEnd", 18)' + enum_list + '];', 1)
    text = text.replace('    19, "sequence_end", true, [typed DwgSequenceEndEntity];\n', '    19, "sequence_end", true, [typed DwgSequenceEndEntity];\n' + "".join(f'    {base + 1 + i}, "{snake(v)}", true, [typed {s}];\n' for i, (v, s, _) in enumerate(VARIANTS)))
    text = text.replace("        18,19,SequenceEnd,DwgSequenceEndEntity;);", "        18,19,SequenceEnd,DwgSequenceEndEntity;\n" + "".join(f"        {base + i},{base + 1 + i},{v},{s};\n" for i, (v, s, _) in enumerate(VARIANTS)) + "    );")
    to_value = "".join(f"            Self::{v}(value) => {{\n                record.fields.insert(0, semio_framework_dsl_record::FieldValue::Enum({base + i}));\n                record.fields.insert({base + 1 + i}, <{s} as semio_framework_dsl_record::DslField>::to_value(value));\n            }}\n" for i, (v, s, _) in enumerate(VARIANTS))
    marker = "                record.fields.insert(19, <DwgSequenceEndEntity as semio_framework_dsl_record::DslField>::to_value(value));\n            }\n"
    assert marker in text
    text = text.replace(marker, marker + to_value)
    from_value = "".join(f"            Some(semio_framework_dsl_record::FieldValue::Enum({base + i})) => Ok(Self::{v}(<{s} as semio_framework_dsl_record::DslField>::from_value(record.get({base + 1 + i}).ok_or(\"{n} body missing\")?)?)),\n" for i, (v, s, n) in enumerate(VARIANTS))
    marker = "            other => Err(format!(\"unknown entity-body kind {other:?}\")),"
    assert marker in text
    text = text.replace(marker, from_value + marker)
    MODEL.write_text(text)

def scalar(kind, language):
    table = {"proto": {"f64": "double", "bool": "bool", "u8": "uint32", "u16": "uint32", "u32": "uint32", "u64": "uint64", "String": "string"},
             "graphql": {"f64": "Float", "bool": "Boolean", "u8": "Int", "u16": "Int", "u32": "Int", "u64": "Float", "String": "String"},
             "ts": {"f64": "Binary64", "bool": "boolean", "u8": "number", "u16": "number", "u32": "number", "u64": "bigint", "String": "string"}}
    return table[language].get(kind, kind)

def unwrap(kind):
    optional = kind.startswith("Option<")
    if optional:
        kind = kind[7:-1]
    repeated = kind.startswith("Vec<")
    if repeated:
        kind = kind[4:-1]
    return kind, optional, repeated

def proto(names):
    out = []
    for name, values in ENUMS.items():
        if name in names:
            out.append(f"enum {name} {{ " + " ".join(f"{snake(name).upper()}_{snake(v).upper()} = {i};" for i, v in enumerate(values)) + " }")
    for name, fields in STRUCTS.items():
        if name not in names:
            continue
        parts = []
        for index, (field, kind) in enumerate(fields, 1):
            inner, optional, repeated = unwrap(kind)
            if kind == "Vec<u8>":
                parts.append(f"bytes {field} = {index};")
            else:
                prefix = "optional " if optional and not repeated else "repeated " if repeated else ""
                parts.append(f"{prefix}{scalar(inner, 'proto')} {field} = {index};")
        out.append(f"message {name} {{ " + " ".join(parts) + " }")
    return "\n".join(out) + "\n"

def graphql(names):
    out = []
    for name, values in ENUMS.items():
        out.append(f"enum {name} {{ " + " ".join(tag(v) for v in values) + " }")
    for name, fields in STRUCTS.items():
        parts = []
        for field, kind in fields:
            inner, optional, repeated = unwrap(kind)
            shape = scalar(inner, "graphql")
            if repeated:
                shape = f"[{shape}!]"
            parts.append(f"{camel(field)}: {shape}{'' if optional else '!'}")
        out.append(f"type {name} {{ " + ", ".join(parts) + " }")
    return "\n".join(out) + "\n"

def typescript():
    out = []
    for name, values in ENUMS.items():
        out.append(f"export type {name} = " + " | ".join(f"'{tag(v)}'" for v in values) + ";")
    for name, fields in STRUCTS.items():
        parts = []
        for field, kind in fields:
            inner, optional, repeated = unwrap(kind)
            shape = scalar(inner, "ts") + ("[]" if repeated else "")
            parts.append(f"{camel(field)}{'?' if optional else ''}: {shape};")
        out.append(f"export interface {name} {{ " + " ".join(parts) + " }")
    return "\n".join(out) + "\n"

def definition(name):
    return name[3].lower() + name[4:]

def json_shape(kind):
    inner, _, repeated = unwrap(kind)
    if inner == "f64":
        shape = {"type": "number"}
    elif inner == "bool":
        shape = {"type": "boolean"}
    elif inner in ("u8", "u16", "u32", "u64"):
        shape = {"type": "integer", "minimum": 0}
    elif inner == "String":
        shape = {"type": "string"}
    else:
        shape = {"$ref": f"#/definitions/{definition(inner)}"}
    return {"type": "array", "items": shape} if repeated else shape

def patch_surfaces():
    for path in [ROOT / "🧬️schema/🛰️.proto", ROOT / "🧬️schema/📸️snapshot/🛰️.proto", ROOT / "🧬️schema/🔺️diff/🛰️.proto"]:
        text = path.read_text()
        if "message DwgMTextEntity" in text or "message DwgLineEntity " not in text:
            print("skip", path)
            continue
        text = text.replace("message DwgLineEntity ", proto(set(STRUCTS) | set(ENUMS)) + "message DwgLineEntity ", 1)
        union = re.search(r"message DwgLogicalObjectBody \{ oneof body \{(.*?)\} \}", text)
        if union:
            last = max(int(n) for n in re.findall(r"= (\d+);", union.group(1)))
            extra = "".join(f"{s} {snake(v)} = {last + 1 + i}; " for i, (v, s, _) in enumerate(VARIANTS)) + f"DwgOpaqueRecord opaque_object = {last + 1 + len(VARIANTS)}; "
            text = text[:union.start(1)] + union.group(1) + extra + text[union.end(1):]
        path.write_text(text)
    for path in [ROOT / "🧬️schema/🔗️.graphql", ROOT / "🧬️schema/📸️snapshot/🔗️.graphql", ROOT / "🧬️schema/🔺️diff/🔗️.graphql"]:
        text = path.read_text()
        if "type DwgMTextEntity" in text or "type DwgLineEntity " not in text:
            print("skip", path)
            continue
        text = text.replace("type DwgLineEntity ", graphql(set(STRUCTS)) + "type DwgLineEntity ", 1)
        extra = list(dict.fromkeys([s for _, s, _ in VARIANTS] + ["DwgOpaqueRecord"]))
        text = re.sub(r"(union DwgLogicalObjectBody = [^\n]*)", lambda m: m.group(1) + " | " + " | ".join(extra), text, count=1)
        path.write_text(text)
    path = ROOT / "🧬️schema/🟦️.ts"
    text = path.read_text()
    if "DwgMTextEntity" not in text:
        text = text.replace("export type DwgEntityBody = ", typescript() + "export type DwgEntityBody = ", 1)
        text = re.sub(r"(export type DwgEntityBody = [^\n]*?);\n", lambda m: m.group(1) + "".join(f" | {{ kind: '{tag(v)}'; value: {s} }}" for v, s, _ in VARIANTS) + ";\n", text, count=1)
        text = re.sub(r"(export type DwgLogicalObjectBody = [^\n]*?);\n", lambda m: m.group(1) + " | { kind: 'opaque'; value: DwgOpaqueRecord };\n", text, count=1)
        path.write_text(text)
    path = ROOT / "🧬️schema/🔣️.json"
    schema = json.loads(path.read_text())
    definitions = schema["definitions"]
    if "mTextEntity" not in definitions:
        for name, values in ENUMS.items():
            definitions[definition(name)] = {"type": "string", "enum": [tag(v) for v in values]}
        for name, fields in STRUCTS.items():
            definitions[definition(name)] = {"type": "object", "additionalProperties": False, "required": [camel(f) for f, k in fields if not k.startswith(("Option<", "Vec<"))], "properties": {camel(f): json_shape(k) for f, k in fields}}
        def branch(kind, name):
            return {"type": "object", "additionalProperties": False, "required": ["kind", "value"], "properties": {"kind": {"const": kind}, "value": {"$ref": f"#/definitions/{definition(name)}"}}}
        union = definitions["entityBody"]
        key = next(k for k in ("oneOf", "anyOf") if k in union)
        union[key] += [branch(tag(v), s) for v, s, _ in VARIANTS]
        body = definitions.get("objectBody")
        if body:
            key = next(k for k in ("oneOf", "anyOf") if k in body)
            body[key].append(branch("opaque", "DwgOpaqueRecord"))
        else:
            print("no logicalObjectBody definition")
        path.write_text(json.dumps(schema, indent=2, ensure_ascii=False) + "\n")

patch_model()
patch_surfaces()
