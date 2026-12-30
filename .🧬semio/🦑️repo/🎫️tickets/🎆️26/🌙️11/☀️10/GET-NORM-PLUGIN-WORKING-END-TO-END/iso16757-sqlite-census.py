"""🧮 Independent size count of the ISO 16757 SQLite fixture: mirrors 📏️cells/🦀️.rs over the JSON document and compares it with the committed census."""
import collections, json, pathlib, sys

base = pathlib.Path(sys.argv[1]) / "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures"
data = json.loads((base / "🔣️.json").read_text())
s = data["snapshot"]
rows, size = collections.Counter(), collections.Counter()
B = lambda t: 0 if t is None else len(t.encode())
F = 8 + 14

def row(table, *cells):
    rows[table] += 1
    size[table] += 8 + sum(cells)

def names(n):
    row("names", B(n["preferred"]["locale"]), B(n["preferred"]["text"]), B(n.get("shortName")))
    for a in n["alternatives"]:
        row("name_alternative", 16, B(a["locale"]), B(a["text"]))

def unit(u):
    if u is None: return 0
    row("unit", 32, B(u["symbol"]), F)
    return 8

def value(v):
    k = v["kind"]
    n = {"boolean": lambda: 8, "integer": lambda: 8, "decimal": lambda: F, "text": lambda: B(v["value"]), "identifier": lambda: B(v["value"]), "enumeration": lambda: B(v["value"]),
         "controlled": lambda: B(v["value"]) + B(v["listId"]), "quantity": lambda: unit(v["unit"]) + F, "range": lambda: unit(v.get("unit")) + 2 * F,
         "null": lambda: B(v["state"]), "reference": lambda: B(v["targetId"]), "list": lambda: 0}[k]()
    row("catalogue_value", len(k), n)
    for item in v["items"] if k == "list" else []:
        row("value_element", 24)
        value(item)

def prop(p):
    value(p["value"])
    row("property_value", 8, B(p["definitionId"]), B(p.get("functionId")))

def extension(v):
    k = v["kind"]
    n = {"Null": lambda: 0, "Boolean": lambda: 8, "Integer": lambda: 8, "Unsigned": lambda: 16, "Float": lambda: F, "Text": lambda: B(v["value"]), "Bytes": lambda: len(v["hex"]) // 2}.get(k, lambda: 0)()
    row("extension_value", len(k), n)
    for item in v["items"] if k == "Array" else []:
        row("extension_element", 24); extension(item)
    for m in v["members"] if k == "Object" else []:
        key, item = (m["key"], m["value"]) if isinstance(m, dict) else m
        row("extension_member", 24, B(key)); extension(item)

def tagged(v):
    if v is None: return {"kind": "Null"}
    if isinstance(v, bool): return {"kind": "Boolean"}
    if isinstance(v, int): return {"kind": "Integer" if v < 0 else "Unsigned"}
    if isinstance(v, float): return {"kind": "Float"}
    if isinstance(v, str): return {"kind": "Text", "value": v}
    if isinstance(v, list): return {"kind": "Array", "items": [tagged(x) for x in v]}
    return {"kind": "Object", "members": [{"key": k, "value": tagged(x)} for k, x in v.items()]}

def node(n):
    if n is None: return 0
    k = n["node"]
    if k == "primitive":
        row("geometry_node", 9, B(n["kind"]))
        for key in n["parameters"]: row("primitive_parameter", 16, B(key), F)
    elif k == "transform":
        row("geometry_node", 9, 6 * F); row("geometry_child", 24); node(n["child"])
    elif k == "boolean":
        row("geometry_node", 7, B(n["operator"]))
        for c in n["children"]: row("geometry_child", 24); node(c)
    else: row("geometry_node", 9, B(n["geometryId"]))
    return 8

c, m, g, d, sel, rule = s["catalogue"], s["catalogue"]["metadata"], s["geometry"], s["dictionary"], s["selection"], s["partNumberRule"]
names(m["names"]); names(c["manufacturer"]["names"])
rb = {"literal": lambda: 7 + B(rule["value"]), "table": lambda: 5 + B(rule["outputColumn"]), "script": lambda: 6 + B(rule["functionId"]) + B(rule["source"])}[rule["kind"]]()
l = m["lifecycle"]
row("document", 48, B(c["id"]), B(l["revision"]), B(l["status"]), B(l["validFrom"]), B(l["validTo"]), B(m["editionProfile"]), B(c["manufacturer"]["id"]), B(c["dictionary"]["id"]), B(c["dictionary"]["version"]), B(d["reference"]["id"]), B(d["reference"]["version"]), B(sel["classId"]), B(sel["seriesId"]), rb, B(s["exchangeProcess"]))
for v in c["productGroups"]: names(v["names"]); row("product_group", 24, B(v["id"]), B(v["dictionarySubjectId"]))
for v in c["productClasses"]:
    names(v["names"]); row("product_class", 24, B(v["id"]), B(v["groupId"]), B(v["parentId"]))
    for k, t in (("requiredPropertyIds", "class_required_property"), ("optionalPropertyIds", "class_optional_property")):
        for x in v[k]: row(t, 16, B(x))
for v in c["productSeries"]:
    names(v["names"]); row("product_series", 24, B(v["id"]), B(v["classId"]), B(v["geometryId"]))
    for k, x in v["sharedPropertyValues"].items(): value(x); row("series_property", 24, B(k))
for v in c["products"]:
    names(v["names"]); row("product", 24, B(v["id"]), B(v["seriesId"]))
    for p in v["parameterDomains"]:
        n = 0
        if p["defaultValue"] is not None: value(p["defaultValue"]); n = 8
        row("parameter_domain", 16, B(p["parameterId"]), n)
        for x in p["allowedValues"]: value(x); row("domain_allowed_value", 24)
    for a in v["variants"]:
        row("product_variant", 16, B(a["id"]), B(a["articleNumber"]), B(a["geometryId"]))
        for k, x in a["parameterValues"].items(): value(x); row("variant_parameter", 24, B(k))
        for x in a["propertyValues"]: prop(x); row("variant_property", 24)
    for x in v["staticProperties"]: prop(x); row("product_static_property", 24)
for v in c["productIndexes"]:
    row("product_index", 16, B(v["id"]), B(v["productId"]), B(v["variantId"]))
    for x in v["searchTags"]: row("index_tag", 16, B(x))
card = lambda x: 8 + (0 if x["max"] is None else 8)
for v in c["propertyDefinitions"]: names(v["names"]); row("property_definition", 24, B(v["id"]), B(v["dataType"]), unit(v["unit"]), card(v["cardinality"]), B(v["kind"]), B(v["dictionaryPropertyId"]))
for k, vs in c["accessories"].items():
    row("accessory_group", 16, B(k))
    for v in vs: row("accessory", 16, B(v["accessoryProductId"]), 8, card(v["quantity"]), B(v["compatibilityCondition"]))
for k, vs in c["compositions"].items():
    row("composition_group", 16, B(k))
    for v in vs: row("composition", 16, B(v["componentProductId"]), 8)
for v in c["descriptiveObjects"]: row("descriptive_object", 16, *(B(v[k]) for k in ("id", "mediaType", "uri", "language", "checksum")))
fields = dict(c["extensions"]["fields"]) if "fields" in c["extensions"] else dict(c["extensions"])
for k, v in fields.items(): extension(tagged(v)); row("extension_entry", 24, B(k))
extension(data["extensionCases"]); row("extension_entry", 24, B("typedTree"))
for lane in ("subjects", "metaSubjects"):
    for v in d[lane]: names(v["names"]); row("dictionary_subject", 24, B(lane), B(v["id"]), B(v["kind"]), B(v["definition"]["locale"]), B(v["definition"]["text"]), B(v["parentId"]))
for v in d["relationships"]: row("dictionary_relationship", 16, B(v["id"]), B(v["kind"]), B(v["sourceId"]), B(v["targetId"]), card(v["cardinality"]))
for v in d["properties"]:
    names(v["names"]); row("dictionary_property", 24, B(v["id"]), B(v["kind"]), B(v["dataType"]), unit(v["unit"]))
    for x in v["applicableSubjectIds"]: row("property_subject", 16, B(x))
    for x in v["valueConstraints"]:
        row("value_constraint", 16, *(0 if x[k] is None else F for k in ("min", "max")))
        for y in x["allowedValues"]: row("constraint_allowed", 16, B(y))
for v in d["controlledLists"]:
    row("controlled_list", 16, B(v["id"]))
    for k, t in (("values", "controlled_value"), ("contextSubjectIds", "controlled_context")):
        for x in v[k]: row(t, 16, B(x))
for k, v in g["objects"].items():
    row("geometry_object", 16, B(k), B(v["id"]), node(v["shape"]), node(v["symbolic"]))
    for x in v["spaces"]: row("space", 16, B(x["id"]), B(x["kind"]), 6 * F)
    for x in v["surfaces"]: row("surface", 16, B(x["id"]), B(x["purpose"]), 6 * F)
    for x in v["ports"]: row("port", 16, B(x["id"]), B(x["medium"]), 6 * F, B(x["portType"]))
    for a, b in v["parameterBindings"].items(): row("geometry_binding", 16, B(a), B(b))
for v in g["primitiveRegistry"]:
    row("primitive_kind", 16, B(v["id"]))
    for x in v["parameters"]: row("primitive_kind_parameter", 16, B(x))
for v in sel["constraints"]: value(v["value"]); row("selection_constraint", 24, B(v["id"]), B(v["propertyId"]), B(v["operator"]))
if rule["kind"] == "table":
    for r in rule["rows"]:
        row("part_number_row", 16)
        for k, x in r.items(): row("part_number_cell", 16, B(k), B(x))
for k, v in s["partNumberInputs"].items(): value(v); row("part_number_input", 24, B(k))

case = json.loads((base / "📏️cells/🔣️.json").read_text())["cases"][0]
wrong = 0
for entry in case["perTable"]:
    t = entry["table"].removeprefix("iso16757_") if hasattr(str, "removeprefix") else entry["table"][len("iso16757_"):]
    mine, kept = (rows[t], size[t]), (entry["rows"], entry["semanticBytes"])
    if mine != kept: wrong += 1; print(t, "counted", mine, "kept", kept)
print(f"{len(case['perTable'])} tables, {wrong} differ; {sum(rows.values())}/{case['rows']} rows, {sum(size.values())}/{case['semanticBytes']} bytes")
