Q = "🚪️io/🪶️sqlite/📸️snapshot/"
SQL = Q + "🗄️.sql"
QTS = Q + "🟦️.ts"
CLASSES = "'finite','nan','positiveInfinity','negativeInfinity'"

KEYS = {"building", "material", "storey", "foundation_type", "site", "terrain", "revision", "family", "view", "sheet", "wall", "column", "element", "filter", "owner", "line_style", "style", "template", "scope_box", "parent", "target"}
STRUCTS = {
    "Point2": [m.F("x", "f64"), m.F("y", "f64")],
    "Point3": [m.F("x", "f64"), m.F("y", "f64"), m.F("z", "f64")],
    "Rgb": [m.F("r", "f64"), m.F("g", "f64"), m.F("b", "f64")],
    "SectionBox": [m.F("min", "Point3"), m.F("max", "Point3")],
    **m.VALUES,
}
SQL_UNIONS = {
    "DetailShape": ("shape", ["closed", "pattern", "colour", "start", "end", "width", "size", "family", "position", "rotation", "mirrored", "min", "max", "view"], dict(m.UNIONS["DetailShape"])),
    "CloudHost": ("on", ["view", "sheet"], dict(m.UNIONS["CloudHost"])),
    "AnnotationHost": ("on", ["storey", "view"], {"Storey": [m.F("storey", "str")], "View": [m.F("view", "str")]}),
    "FoundationSupport": ("support", ["wall", "offset", "axis", "position", "rotation", "column"], dict(m.UNIONS["FoundationSupport"])),
    "Axis": ("axis", ["start", "end", "bulge"], {"Line": [m.F("start", "Point2"), m.F("end", "Point2")], "Arc": [m.F("start", "Point2"), m.F("end", "Point2"), m.F("bulge", "f64")]}),
}
HOST_PREFIX = {"CloudHost": "on_", "AnnotationHost": "on_", "Axis": "axis_"}
SYMBOLS = {**m.ENUMS, "Phase": ["Existing", "New", "Demolished", "Temporary"], "DetailLevel": ["Coarse", "Medium", "Fine"]}
SYMBOLS["ViewCategory"] = ["Walls", "CurtainWalls", "Columns", "Beams", "Slabs", "Roofs", "Openings", "Stairs", "Railings", "Spaces", "Grids", "Markers"] + m.ADDED_MEMBERS["ViewCategory"]


def quoted(values):
    return ",".join(f"'{v}'" for v in values)


def float_check(name, nullable):
    body = f"{name}_bits IS NOT NULL AND {name}_class IS NOT NULL AND {name}_class IN({CLASSES}) AND (({name}_class='finite' AND {name} IS NOT NULL) OR ({name}_class IN('nan','positiveInfinity','negativeInfinity') AND {name} IS NULL))"
    return f"CHECK(({name} IS NULL AND {name}_bits IS NULL AND {name}_class IS NULL) OR ({body}))" if nullable else f"CHECK(({body}))"


class Out:
    """🗃️ Columns, table checks, presence predicates and nullness predicates of one flattened field."""

    def __init__(self):
        self.columns, self.checks, self.present, self.absent = [], [], [], []

    def take(self, other):
        self.columns += other.columns
        self.checks += other.checks
        self.present += other.present
        self.absent += other.absent


def flatten(f, prefix="", nullable=False):
    t, optional = f["type"], f["kind"] in ("o", "a")
    null = nullable or optional
    name = prefix + {"order": "sort_order"}.get(f["name"], f["name"])
    out = Out()

    def scalar(column, kind, check=None):
        line = f"{column} {kind}" + ("" if null else " NOT NULL")
        if check:
            line += f" CHECK({check})" if not (optional or nullable) or check.startswith(column + " IS NULL") else f" CHECK({check})"
        out.columns.append(line)
        out.absent.append(f"{column} IS NULL")
        if not optional:
            out.present.append(f"{column} IS NOT NULL")

    if t == "str":
        scalar(name + "_key" if f["name"] in KEYS else name, "TEXT")
    elif t == "bool":
        scalar(name, "INTEGER", f"{name} IN(0,1)")
    elif t in INTEGER_RANGE:
        low, high = INTEGER_RANGE[t]
        scalar(name, "INTEGER", f"{name}>={low} AND {name}<={high}")
    elif t == "f64":
        out.columns += [f"{name} REAL", f"{name}_bits INTEGER" + ("" if null else " NOT NULL"), f"{name}_class TEXT" + ("" if null else " NOT NULL")]
        out.checks.append(float_check(name, null))
        out.absent += [f"{name} IS NULL", f"{name}_bits IS NULL", f"{name}_class IS NULL"]
        if not optional:
            out.present += [f"{name}_bits IS NOT NULL", f"{name}_class IS NOT NULL"]
    elif t in SYMBOLS:
        scalar(name, "TEXT", f"{name} IN({quoted(SYMBOLS[t])})")
    elif t in STRUCTS:
        for inner in STRUCTS[t]:
            out.take(flatten(inner, name + "_", null))
        if optional:
            out.present = []
    elif t in SQL_UNIONS:
        out.take(union(t, HOST_PREFIX.get(t, ""), name, null))
    else:
        raise SystemExit(f"no SQL shape for {t}")
    return out


def union(t, prefix, field, nullable):
    stem, order, variants = SQL_UNIONS[t]
    kind = (field if t != "AnnotationHost" and t != "CloudHost" else "on") + "_kind"
    out = Out()
    line = f"{kind} TEXT" + ("" if nullable else " NOT NULL") + f" CHECK({kind} IN({quoted(variants)}))"
    out.columns.append(line)
    columns = {}
    for name in order:
        spec = next(f for fields in variants.values() for f in fields if f["name"] == name)
        inner = flatten({**spec, "kind": "r"}, prefix, True)
        columns[name] = (spec, inner)
        out.columns += inner.columns
        out.checks += inner.checks
    cases = []
    for variant, fields in variants.items():
        used = {f["name"]: f for f in fields}
        terms = [f"{kind}='{variant}'"]
        for name, (spec, inner) in columns.items():
            if name not in used:
                terms += inner.absent
            elif used[name]["kind"] == "r":
                terms += [a.replace(" IS NULL", " IS NOT NULL") for a in inner.absent if not is_query(a, inner)]
        cases.append("(" + " AND ".join(terms) + ")")
    check = " OR ".join(cases)
    if nullable:
        absent = [f"{kind} IS NULL"] + [a for _, inner in columns.values() for a in inner.absent]
        check = "(" + " AND ".join(absent) + ") OR " + check
    out.checks.append(f"CHECK({check})")
    out.present.append(f"{kind} IS NOT NULL")
    out.absent = [f"{kind} IS NULL"] + [a for _, inner in columns.values() for a in inner.absent]
    return out


def is_query(predicate, inner):
    """🔎️ Whether `predicate` names the nullable query column of a float or an optional member of a nested union."""
    column = predicate.split(" ")[0]
    if f"{column}_bits IS NULL" in inner.absent:
        return True
    declared = next(c for c in inner.columns if c.split(" ")[0] == column)
    return any(column.startswith(p) for p in ("axis_start", "axis_end", "axis_bulge"))


def create_table(table, owner, fields):
    out = Out()
    for f in fields:
        out.take(flatten(f))
    lead = ["id INTEGER PRIMARY KEY", *owner, "ordinal INTEGER NOT NULL CHECK(ordinal>=0)"]
    return f"CREATE TABLE {table} (" + ", ".join(lead + ([] if owner[0].startswith("document_id") is False else ["map_key TEXT NOT NULL"]) + out.columns + out.checks) + ");"


def entity_table(table, fields):
    return create_table(table, ["document_id INTEGER NOT NULL REFERENCES bim_document(id)"], fields)


def child_table(table, parent, fields):
    return create_table(table, [f"{parent[4:]}_id INTEGER NOT NULL REFERENCES {parent}(id)"], fields)


def table_of(key):
    singular = {"details": "detail", "scope_boxes": "scope_box", "foundations": "foundation"}.get(key, key[:-1])
    return "bim_" + singular


VERTEX = [m.F("x", "f64"), m.F("y", "f64"), m.F("bulge", "f64")]
point_fields = STRUCTS["Point2"]


def scalar_fields(record):
    fields = [m.F("target", "str")] if record == "ElementMembership" else m.RECORDS[record]
    return [f for f in fields if not is_list(f["type"])]


new_tables = [entity_table(table_of(key), scalar_fields(record)) for key, record, _ in m.MAPS]
schedule_filter = next(line for line in read(SQL).split("\n") if line.startswith("CREATE TABLE bim_schedule_filter "))
new_tables += [
    child_table("bim_project_pen_width", "bim_project", [m.F("value", "f64")]),
    child_table("bim_line_style_pattern", "bim_line_style", [m.F("value", "f64")]),
    child_table("bim_view_filter_category", "bim_view_filter", [m.F("category", "ElementClassSymbol")]) if False else "",
    f"CREATE TABLE bim_view_filter_category (id INTEGER PRIMARY KEY, view_filter_id INTEGER NOT NULL REFERENCES bim_view_filter(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), category TEXT NOT NULL CHECK(category IN({quoted(load_json('🧬️schema/🔣️.json')['$defs']['ElementClass']['enum'])})));",
    schedule_filter.replace("bim_schedule_filter", "bim_view_filter_rule").replace("schedule_id INTEGER NOT NULL REFERENCES bim_schedule(id)", "view_filter_id INTEGER NOT NULL REFERENCES bim_view_filter(id)"),
    child_table("bim_detail_vertex", "bim_detail", VERTEX),
    "CREATE TABLE bim_detail_hole (id INTEGER PRIMARY KEY, detail_id INTEGER NOT NULL REFERENCES bim_detail(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0));",
    child_table("bim_detail_hole_vertex", "bim_detail_hole", VERTEX),
    child_table("bim_detail_parameter", "bim_detail", m.VALUES["DetailParameter"]),
    child_table("bim_revision_cloud_point", "bim_revision_cloud", point_fields),
    child_table("bim_terrain_point", "bim_terrain", STRUCTS["Point3"]),
    child_table("bim_terrain_boundary", "bim_terrain", point_fields),
    child_table("bim_building_pad_vertex", "bim_building_pad", VERTEX),
    child_table("bim_roof_edge", "bim_roof", m.VALUES["RoofEdge"]),
]


def table_line(table):
    return next(line for line in read(SQL).split("\n") if line.startswith(f"CREATE TABLE {table} ("))


def add_columns(table, fields, prefix=""):
    line = table_line(table)
    out = Out()
    for f in fields:
        out.take(flatten(f, prefix))
    at = line.find(", CHECK(")
    at = len(line) - 2 if at < 0 else at
    changed = line[:at] + "".join(", " + c for c in out.columns) + line[at:]
    changed = changed[:-2] + "".join(", " + c for c in out.checks) + ");"
    sub(SQL, line + "\n", changed + "\n")


added = m.ADDED_FIELDS
add_columns("bim_project", [f for f in added["Project"] if not is_list(f["type"])])
add_columns("bim_site", added["Site"])
add_columns("bim_material", added["Material"])
line = table_line("bim_dimension")
kind_column = f"kind TEXT NOT NULL CHECK(kind IN({quoted(m.ENUMS['DimensionKind'])}))"
sub(SQL, line, line.replace("name TEXT NOT NULL,", f"name TEXT NOT NULL, {kind_column},", 1))
add_columns("bim_view", added["View"])
add_columns("bim_viewport", added["Viewport"])
add_columns("bim_stair", added["Stair"])
sub(SQL, "\n" + table_line("bim_view_hidden"), "")

roof_kinds = {"Flat": [], "Shed": ["pitch", "direction"], "Gable": ["pitch", "ridge_direction"], "Hip": ["pitch"], "Mansard": ["lower_pitch", "upper_pitch", "break_height"], **{v: [f["name"] for f in fields if not is_list(f["type"])] for v, fields in m.NEW_ROOF_SHAPES}}
roof_columns = ["pitch", "direction", "ridge_direction", "lower_pitch", "upper_pitch", "break_height", "rise", "break_run"]
line = table_line("bim_roof")
changed = line.replace("shape_kind IN('Flat','Shed','Gable','Hip','Mansard')", f"shape_kind IN({quoted(roof_kinds)})")
last = changed.index("break_height_class TEXT") + len("break_height_class TEXT")
changed = changed[:last] + "".join(f", {c} REAL, {c}_bits INTEGER, {c}_class TEXT" for c in ("rise", "break_run")) + changed[last:]
changed = changed[: changed.index(", CHECK((shape_kind=")]
cases = []
for kind, used in roof_kinds.items():
    terms = [f"shape_kind='{kind}'"]
    for c in roof_columns:
        terms += [f"{c}_bits IS NOT NULL", f"{c}_class IS NOT NULL"] if c in used else [f"{c} IS NULL", f"{c}_bits IS NULL", f"{c}_class IS NULL"]
    cases.append("(" + " AND ".join(terms) + ")")
changed += f", {float_check('rise', True)}, {float_check('break_run', True)}, CHECK({' OR '.join(cases)}));"
sub(SQL, line, changed)

old_json = load_json("🧬️schema/🔣️.json")["$defs"]
for name, members in m.ADDED_MEMBERS.items():
    before = [v for v in old_json[name]["enum"] if v not in members]
    text = read(SQL)
    save(SQL, text.replace(f"IN({quoted(before)})", f"IN({quoted(old_json[name]['enum'])})"))
append_text = read(SQL).rstrip("\n") + "\n" + "\n".join(t for t in new_tables if t) + "\n"
save(SQL, append_text)
sub(Q + "🗄️schema/🟦️.ts", re.search(r"BIM_MODEL_SQLITE_SCHEMA=.*;", read(Q + "🗄️schema/🟦️.ts")).group(0), "BIM_MODEL_SQLITE_SCHEMA=" + json.dumps(read(SQL), ensure_ascii=False) + ";") if "BIM_MODEL_SQLITE_SCHEMA=" in read(Q + "🗄️schema/🟦️.ts") else None

# ---- TypeScript codec
ts = read(QTS)
for name, members in m.ADDED_MEMBERS.items():
    before = [v for v in old_json[name]["enum"] if v not in members]
    old, new = (",".join(f'"{v}"' for v in values) for values in (before, old_json[name]["enum"]))
    ts = ts.replace(f"[{old}]", f"[{new}]")
save(QTS, ts)

CODECS = {"str": "text", "bool": "boolean", "f64": "number", "u32": "uint", "u8": "byte", "i32": "int", "Point2": "point", "Point3": "point3", "Rgb": "color", "SectionBox": "sectionBox", "Axis": "axis", "AnnotationHost": "annotationHost"}


def lower(name):
    return name[0].lower() + name[1:]


DEFAULTS = {"str": '""', "u32": "0", "DimensionKind": '"Linear"', "ProjectUnits": '{length:"Metre",area:"SquareMetre",volume:"CubicMetre",angle:"Degree",slope:"Percent",length_precision:2,area_precision:2,volume_precision:2,angle_precision:2}'}


def codec(f):
    t = f["type"]
    base = CODECS.get(t) or lower(t)
    if f["kind"] == "d":
        return f"defaulted({base},{DEFAULTS[t]})"
    if f["kind"] not in ("o", "a"):
        return base
    return "optionalNumber" if t == "f64" else f"optional({base})"


def entity(name, fields, type_name=None):
    scalars = ",".join(f'["{f["name"]}",{codec(f)}]' for f in fields if not is_list(f["type"]))
    lists = [f["name"] for f in fields if is_list(f["type"])]
    nested = f",{json.dumps(lists, separators=(',', ':'))}" if lists else ""
    return f"const {name}=entity<domain.{type_name or name[0].upper() + name[1:]}>([{scalars}]{nested});"


def symbols(name, members):
    return f"const {lower(name)}=symbol<domain.{name}>({json.dumps(members, separators=(',', ':'))});"


def variant(t):
    _, order, variants = SQL_UNIONS[t]
    rules, children, fields = [], [], []
    for v, specs in variants.items():
        rules.append(f"{v}:{json.dumps([f['name'] for f in specs if not is_list(f['type'])], separators=(',', ':'))}")
        lists = [f["name"] for f in specs if is_list(f["type"])]
        if lists:
            children.append(f"{v}:{json.dumps(lists, separators=(',', ':'))}")
    for name in order:
        spec = next(f for specs in variants.values() for f in specs if f["name"] == name)
        fields.append(f'["{name}",{codec(spec)}]')
    tail = f",[],{{{','.join(children)}}}" if children else ""
    return f"const {lower(t)}=variant<domain.{t}>({{{','.join(rules)}}},[{','.join(fields)}]{tail});"


declarations = ["const byte=integer(0,255);", "const defaulted=<T>(codec:Codec<T>,fallback:T):Codec<T|undefined>=>({width:codec.width,to:v=>codec.to(v===undefined?fallback:v),from:c=>{const v=codec.from(c);return JSON.stringify(v)===JSON.stringify(fallback)?undefined:v}});"]
declarations += [symbols(name, members) for name, members in m.ENUMS.items()]
declarations.append(symbols("DetailLevel", SYMBOLS["DetailLevel"]))
declarations += [entity(lower(name), m.VALUES[name], name) for name in ("ProjectUnits", "Georeference", "DetailParameter", "CalloutMark", "GraphicOverride", "RoofEdge")]
declarations += [variant(name) for name in ("DetailShape", "CloudHost", "FoundationSupport")]

for member in ("viewCategory", "elementClass", "scheduleFilter", "viewCrop", "sectionBox", "point3", "annotationHost", "phase", "axis"):
    assert f"const {member}=" in read(QTS), member


def move_declaration(prefix):
    """🚚️ Takes one codec declaration out of its place so it can be declared before its first use."""
    text = read(QTS)
    line = re.search(rf"^const {prefix}=.*\n", text, re.M).group(0)
    save(QTS, text.replace(line, "", 1))
    return line.rstrip("\n")


ahead = [move_declaration("point3"), move_declaration("sectionBox")]
detail_level = "detail\",symbol([\"Coarse\",\"Medium\",\"Fine\"])"
new_entities = []
for key, record, _ in m.MAPS:
    if record != "ElementMembership":
        new_entities.append(entity(lower(record), m.RECORDS[record], record))
sub(QTS, "const material=entity<", "\n".join(ahead + declarations) + "\nconst material=entity<")
sub(QTS, "const collections=[", "\n".join(new_entities) + "\nconst collections=[")
sub(QTS, ',["groups","bim_group",group]\n', ',["groups","bim_group",group]\n ,' + ",".join(f'["{key}","{table_of(key)}",{"membership" if record == "ElementMembership" else lower(record)}]' for key, record, _ in m.MAPS) + "\n")

sub(QTS, 'const project=entity<domain.Project>([["name",text],["description",text],["author",text],["organization",text]],["phase_names"]);', entity("project", [m.F("name", "str"), m.F("description", "str"), m.F("author", "str"), m.F("organization", "str"), *m.ADDED_FIELDS["Project"]]).replace('["pen_widths"]', '["phase_names","pen_widths"]'))
project_line = re.search(r"^const project=.*$", read(QTS), re.M).group(0)
project_declaration = move_declaration("project")
sub(QTS, "const collections=[", project_declaration + "\nconst collections=[")
sub(QTS, '["true_north",number]],["boundary"]);', '["true_north",number],["georeference",optional(georeference)]],["boundary"]);')
sub(QTS, '["specific_heat",number]]);', '["specific_heat",number],["cut_hatch",optional(text)],["surface_hatch",optional(text)]]);')
sub(QTS, '["lock",optionalNumber],["name",text]],["anchors"]);', '["lock",optionalNumber],["name",text],["kind",defaulted(dimensionKind,"Linear")]],["anchors"]);')
view_extra = ",".join(f'["{f["name"]}",{codec(f)}]' for f in m.ADDED_FIELDS["View"])
sub(QTS, '["detail",symbol(["Coarse","Medium","Fine"])]],["hidden"]);', f'["detail",symbol(["Coarse","Medium","Fine"])],{view_extra}]);')
sub(QTS, '["table",optional(tableFrame)]]);', '["table",optional(tableFrame)],["detail_number",optional(text)]]);')
sub(QTS, '["phase",phase],["name",text]],["top"]);\nconst railingHost', '["phase",phase],["name",text],["winders",defaulted(uint,0)]],["top"]);\nconst railingHost')
sub(QTS, 'Mansard:["lower_pitch","upper_pitch","break_height"]}', 'Mansard:["lower_pitch","upper_pitch","break_height"],Barrel:["rise","ridge_direction"],Butterfly:["pitch","ridge_direction"],Gambrel:["lower_pitch","upper_pitch","break_run","ridge_direction"],PerEdge:[]}')
sub(QTS, '["break_height",number]],["Flat"]);', '["break_height",number],["rise",number],["break_run",number]],["Flat"],{PerEdge:["edges"]});')
sub(QTS, "for(const[key,c]of fields)if(rules[kind]!.includes(key))payload[key]=c.from(cursor);else cursor.empty(c.width);", "for(const[key,c]of fields)if(rules[kind]!.includes(key)){const item=c.from(cursor);if(item!==undefined)payload[key]=item}else cursor.empty(c.width);")
sub(QTS, ',views:[["hidden","bim_view_hidden",viewCategory]],', ',line_styles:[["pattern","bim_line_style_pattern",number]],view_filters:[["categories","bim_view_filter_category",elementClass],["rules","bim_view_filter_rule",scheduleFilter]],revision_clouds:[["boundary","bim_revision_cloud_point",point]],terrains:[["points","bim_terrain_point",point3],["boundary","bim_terrain_boundary",point]],building_pads:[["boundary","bim_building_pad_vertex",vertex]],')
sub(QTS, 'await add(sequence(snapshot.project.phase_names).length);', 'await add(sequence(snapshot.project.phase_names).length+sequence(snapshot.project.pen_widths).length);')
sub(QTS, ' case"property_templates":for(const def', ' case"roofs":if(typeof v.shape!=="string"&&"PerEdge"in v.shape)await add(sequence(v.shape.PerEdge.edges).length);break;\n case"details":if("Line"in v.shape)await add(sequence(v.shape.Line.path).length);else if("Region"in v.shape){await add(sequence(v.shape.Region.boundary).length+sequence(v.shape.Region.holes).length);for(const h of sequence<domain.Vertex[]>(v.shape.Region.holes))await add(sequence(h).length)}else if("Component"in v.shape)await add(sequence(v.shape.Component.parameters).length);break;\n case"property_templates":for(const def')
sub(QTS, "await ordered(p,\"bim_phase_name\",projectId,snapshot.project.phase_names,text);", "await ordered(p,\"bim_phase_name\",projectId,snapshot.project.phase_names,text);await ordered(p,\"bim_project_pen_width\",projectId,snapshot.project.pen_widths,number);")
sub(QTS, ' case"wall_sweeps":await writeProfile(p,id,7,v.profile);break;', ' case"wall_sweeps":await writeProfile(p,id,7,v.profile);break;\n case"roofs":if(typeof v.shape!=="string"&&"PerEdge"in v.shape)await ordered(p,"bim_roof_edge",id,v.shape.PerEdge.edges,roofEdge);break;\n case"details":await writeDetail(p,id,v.shape);break;')
sub(QTS, 'projectValue.phase_names=await readOrdered(r,"bim_phase_name",pr.rowid,text);', 'projectValue.phase_names=await readOrdered(r,"bim_phase_name",pr.rowid,text);const pens=await readOrdered(r,"bim_project_pen_width",pr.rowid,number);if(pens.length)projectValue.pen_widths=pens;')
sub(QTS, ' case"wall_sweeps":value.profile=await readProfile(r,row.rowid,7);break;', ' case"wall_sweeps":value.profile=await readProfile(r,row.rowid,7);break;\n case"roofs":{const edges=await readOrdered(r,"bim_roof_edge",row.rowid,roofEdge);if(typeof value.shape!=="string"&&"PerEdge"in value.shape)value.shape.PerEdge.edges=edges;else if(edges.length)fail("edges on a roof without per-edge slopes");break}\n case"details":await readDetail(r,row.rowid,value.shape);break;')
helpers = '''async function writeDetail(p:ArtifactSqliteProjection,parent:bigint,value:domain.DetailShape):Promise<void>{
 if("Line"in value)await ordered(p,"bim_detail_vertex",parent,value.Line.path,vertex);
 else if("Region"in value){await ordered(p,"bim_detail_vertex",parent,value.Region.boundary,vertex);const holes=sequence(value.Region.holes);for(let i=0;i<holes.length;i++){const hole=await p.insert("bim_detail_hole",[parent,BigInt(i)]);await ordered(p,"bim_detail_hole_vertex",hole,holes[i],vertex)}}
 else if("Component"in value)await ordered(p,"bim_detail_parameter",parent,value.Component.parameters,detailParameter);
}
'''
reader = '''async function readDetail(r:Reader,parent:bigint,value:domain.DetailShape):Promise<void>{
 const vertices=await readOrdered(r,"bim_detail_vertex",parent,vertex),parameters=await readOrdered(r,"bim_detail_parameter",parent,detailParameter),holes:domain.Vertex[][]=[];
 for(const row of await r.group("bim_detail_hole",parent)){const c=await r.take(row,3);c.done();holes.push(await readOrdered(r,"bim_detail_hole_vertex",row.rowid,vertex))}
 if("Line"in value)value.Line.path=vertices;else if("Region"in value){value.Region.boundary=vertices;value.Region.holes=holes}else if(vertices.length)fail("vertices on a shape without outline");
 if("Component"in value)value.Component.parameters=parameters;else if(parameters.length)fail("parameters on a shape without family");
 if(holes.length&&!("Region"in value))fail("holes on a shape without region");
}
'''
sub(QTS, "function propertyCells(", helpers + "function propertyCells(")
sub(QTS, "function propertyFrom(", reader + "function propertyFrom(")
