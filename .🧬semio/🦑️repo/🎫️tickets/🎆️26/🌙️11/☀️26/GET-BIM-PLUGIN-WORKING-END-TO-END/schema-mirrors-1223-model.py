"""🧬️ Declarative model of the schema additions of `schema-design-1223.md`, shared by the mirror writers."""


def F(name, type_, kind="r", **bounds):
    return {"name": name, "type": type_, "kind": kind, "b": bounds}


def L(item):
    return ("list", item)


POSITIVE = {"exclusiveMinimum": 0}
NONNEG = {"minimum": 0}
PEN = {"minimum": 1, "maximum": 9}
PRECISION = {"minimum": 0, "maximum": 6}

ENUMS = {
    "DimensionKind": ["Linear", "Angular", "Radial", "Diameter"],
    "SpotKind": ["Elevation", "Coordinate", "Slope"],
    "SlopeFormat": ["Percent", "Ratio", "Degrees"],
    "LengthUnit": ["Metre", "Centimetre", "Millimetre", "FootInch"],
    "AreaUnit": ["SquareMetre", "SquareFoot"],
    "VolumeUnit": ["CubicMetre", "Litre", "CubicFoot"],
    "AngleUnit": ["Degree", "Radian"],
}

ADDED_MEMBERS = {
    "ViewKind": ["Drafting"],
    "ViewCategory": ["Foundations", "Terrain", "Details", "Ceilings", "Ramps", "Components", "Mep"],
    "DimensionUnit": ["FootInch"],
    "TagCategory": ["Keynote"],
    "FamilyCategory": ["Detail"],
    "ScheduleCategory": ["Foundation", "Keynote"],
    "ElementClass": ["Foundation"],
    "TemplateTarget": ["Foundation", "FoundationType"],
}

GRAPHIC = [
    F("hidden", "bool", "o"),
    F("halftone", "bool", "o"),
    F("line_weight", "u8", "o", **PEN),
    F("line_style", "str", "o"),
    F("colour", "Rgb", "o"),
    F("pattern", "str", "o"),
]

VALUES = {
    "ProjectUnits": [
        F("length", "LengthUnit"),
        F("area", "AreaUnit"),
        F("volume", "VolumeUnit"),
        F("angle", "AngleUnit"),
        F("slope", "SlopeFormat"),
        F("length_precision", "u32", **PRECISION),
        F("area_precision", "u32", **PRECISION),
        F("volume_precision", "u32", **PRECISION),
        F("angle_precision", "u32", **PRECISION),
    ],
    "Georeference": [
        F("crs", "str", minLength=1),
        F("description", "str"),
        F("geodetic_datum", "str"),
        F("vertical_datum", "str"),
        F("map_projection", "str"),
        F("map_zone", "str"),
        F("eastings", "f64"),
        F("northings", "f64"),
        F("height", "f64"),
        F("rotation", "f64"),
        F("scale", "f64", **POSITIVE),
    ],
    "DetailParameter": [F("name", "str"), F("value", "str")],
    "CalloutMark": [F("head", "Point2"), F("corner_radius", "f64", **NONNEG)],
    "GraphicOverride": GRAPHIC,
    "RoofEdge": [F("slope", "f64", "o")],
}

UNIONS = {
    "DetailShape": [
        ("Line", [F("path", L("Vertex"), minItems=2), F("closed", "bool")]),
        ("Region", [F("boundary", L("Vertex"), minItems=3), F("holes", L(L("Vertex")), "v"), F("pattern", "str", "o"), F("colour", "Rgb", "o")]),
        ("Insulation", [F("start", "Point2"), F("end", "Point2"), F("width", "f64", **POSITIVE)]),
        ("Break", [F("start", "Point2"), F("end", "Point2"), F("size", "f64", **POSITIVE)]),
        ("Component", [F("family", "str"), F("position", "Point2"), F("rotation", "f64"), F("mirrored", "bool"), F("parameters", L("DetailParameter"), "v")]),
        ("Callout", [F("min", "Point2"), F("max", "Point2"), F("view", "str")]),
    ],
    "CloudHost": [("View", [F("view", "str")]), ("Sheet", [F("sheet", "str")])],
    "FoundationSupport": [
        ("Wall", [F("wall", "str"), F("offset", "f64")]),
        ("Line", [F("axis", "Axis")]),
        ("Point", [F("position", "Point2"), F("rotation", "f64")]),
        ("Column", [F("column", "str")]),
    ],
}

NEW_ROOF_SHAPES = [
    ("Barrel", [F("rise", "f64", **POSITIVE), F("ridge_direction", "f64")]),
    ("Butterfly", [F("pitch", "f64", exclusiveMinimum=0, exclusiveMaximum=1.5707963267948966), F("ridge_direction", "f64")]),
    ("Gambrel", [F("lower_pitch", "f64"), F("upper_pitch", "f64"), F("break_run", "f64", **POSITIVE), F("ridge_direction", "f64")]),
    ("PerEdge", [F("edges", L("RoofEdge"), "v")]),
]

RECORDS = {
    "Pin": [F("reason", "str", "v")],
    "LineStyle": [F("name", "str"), F("weight", "u8", **PEN), F("pattern", L("f64"), "v"), F("colour", "Rgb", "o")],
    "ObjectStyle": [F("projection_weight", "u8", **PEN), F("cut_weight", "u8", **PEN), F("line_style", "str", "o"), F("colour", "Rgb", "o")],
    "ViewTemplate": [
        F("name", "str"),
        F("scale", "u32", "o"),
        F("detail", "DetailLevel", "o"),
        F("phase", "Phase", "o"),
        F("top", "f64", "o"),
        F("cut_height", "f64", "o"),
        F("bottom", "f64", "o"),
    ],
    "ViewFilter": [F("name", "str"), F("categories", L("ElementClass"), "v", minItems=1), F("rules", L("ScheduleFilter"), "v")],
    "ElementOverride": [F("view", "str"), F("element", "str"), F("graphic", "GraphicOverride")],
    "DetailItem": [F("on", "AnnotationHost"), F("shape", "DetailShape"), F("line_style", "str", "o"), F("order", "i32")],
    "Spot": [
        F("on", "AnnotationHost"),
        F("kind", "SpotKind"),
        F("position", "Point2"),
        F("element", "str", "o"),
        F("offset", "Point2"),
        F("slope_format", "SlopeFormat"),
        F("style", "str"),
        F("name", "str", "v"),
    ],
    "ScopeBox": [
        F("building", "str"),
        F("name", "str"),
        F("origin", "Point2"),
        F("rotation", "f64"),
        F("width", "f64", **POSITIVE),
        F("depth", "f64", **POSITIVE),
        F("bottom", "f64"),
        F("top", "f64"),
    ],
    "RevisionCloud": [
        F("on", "CloudHost"),
        F("revision", "str"),
        F("boundary", L("Point2"), "v", minItems=3),
        F("arc", "f64", minimum=2, maximum=50),
        F("name", "str", "v"),
    ],
    "Keynote": [F("code", "str", minLength=1), F("text", "str", "v"), F("parent", "str", "o")],
    "FoundationType": [F("name", "str"), F("width", "f64", **POSITIVE), F("depth", "f64", **POSITIVE), F("length", "f64", **POSITIVE), F("material", "str")],
    "Foundation": [
        F("storey", "str"),
        F("foundation_type", "str"),
        F("support", "FoundationSupport"),
        F("top_offset", "f64"),
        F("phase", "Phase"),
        F("name", "str", "v"),
    ],
    "Terrain": [
        F("site", "str"),
        F("name", "str"),
        F("points", L("Point3"), "v", minItems=3, maxItems=20000),
        F("boundary", L("Point2"), "v"),
        F("material", "str"),
        F("contour_interval", "f64", **POSITIVE),
    ],
    "BuildingPad": [
        F("terrain", "str"),
        F("name", "str"),
        F("boundary", L("Vertex"), "v", minItems=3),
        F("elevation", "f64"),
        F("thickness", "f64", **POSITIVE),
        F("batter", "f64", **NONNEG),
        F("material", "str"),
    ],
    "CategoryOverride": [F("owner", "str"), F("category", "ViewCategory"), F("graphic", "GraphicOverride")],
    "FilterOverride": [F("owner", "str"), F("filter", "str"), F("graphic", "GraphicOverride"), F("order", "f64", "o")],
}

PATCHES = {name: fields for name, fields in RECORDS.items()}
PATCHES["CategoryOverride"] = GRAPHIC
PATCHES["ElementOverride"] = GRAPHIC
PATCHES["FilterOverride"] = GRAPHIC + [F("order", "f64", "o")]

MAPS = [
    ("pins", "Pin", "📌️"),
    ("line_styles", "LineStyle", "〰️"),
    ("object_styles", "ObjectStyle", "🖋️"),
    ("view_templates", "ViewTemplate", "🧩️"),
    ("view_filters", "ViewFilter", "🔎️"),
    ("element_overrides", "ElementOverride", "👁️"),
    ("details", "DetailItem", "✏️"),
    ("spots", "Spot", "🎯️"),
    ("scope_boxes", "ScopeBox", "📦️"),
    ("revision_clouds", "RevisionCloud", "☁️"),
    ("keynotes", "Keynote", "🔑️"),
    ("keynote_assignments", "ElementMembership", "🪪️"),
    ("foundation_types", "FoundationType", "⚓️"),
    ("foundations", "Foundation", "🦶️"),
    ("terrains", "Terrain", "⛰️"),
    ("building_pads", "BuildingPad", "🚜️"),
    ("category_overrides", "CategoryOverride", "🙈️"),
    ("filter_overrides", "FilterOverride", "🫥️"),
]
FIRST_TAG = 26000

ADDED_FIELDS = {
    "Project": [
        F("number", "str", "d"),
        F("client", "str", "d"),
        F("address", "str", "d"),
        F("status", "str", "d"),
        F("issue_date", "str", "d", pattern="^$|^[0-9]{4}-[0-9]{2}-[0-9]{2}$"),
        F("units", "ProjectUnits", "d"),
        F("pen_widths", L("f64"), "d", maxItems=9),
    ],
    "Site": [F("georeference", "Georeference", "o")],
    "Material": [F("cut_hatch", "str", "o"), F("surface_hatch", "str", "o")],
    "Dimension": [F("kind", "DimensionKind", "d")],
    "View": [
        F("template", "str", "o"),
        F("top", "f64", "o"),
        F("bottom", "f64", "o"),
        F("section_box", "SectionBox", "o"),
        F("scope_box", "str", "o"),
        F("callout", "CalloutMark", "o"),
    ],
    "Viewport": [F("detail_number", "str", "o")],
    "Stair": [F("winders", "u32", "d", minimum=0, maximum=8)],
}
REMOVED_FIELDS = {"View": ["hidden"]}
PATCHED_CHANGES = ["Project", "Site", "Material", "View", "Viewport", "Stair"]

SIX = [F(f["name"], f["type"], "a", **f["b"]) for f in GRAPHIC]
ORDER = [F("order", "f64", "a")]


def M(kind, emoji, group, en, de, fields, inverse=None):
    return {"kind": kind, "emoji": emoji, "group": group, "en": en, "de": de, "fields": fields, "inverse": inverse}


ELEMENTS = "✏️element-operations"
SHEETS = "📜️annotation-and-sheets"
COORDINATION = "🤝️components-and-coordination"
BUILDING = "🏯️building-elements"
TYPES = "💎️types-and-materials"


def ID():
    return F("id", "str")


def creating(kind, emoji, group, record, field, en, de):
    return M(f"create-{kind}", emoji, group, f"Create {en}", f"{de} erstellen", [ID(), F(field, record)])


def deleting(kind, emoji, group, en, de):
    return M(f"delete-{kind}", emoji, group, f"Delete {en}", f"{de} löschen", [ID()], 4096)


def setting(kind, emoji, group, record, en, de, skip=()):
    fields = [ID()]
    for f in RECORDS[record]:
        if f["name"] in skip:
            continue
        fields.append(F(f["name"], f["type"], "a" if f["kind"] == "o" else "o", **f["b"]))
    return M(f"set-{kind}", emoji, group, f"Change {en}", f"{de} ändern", fields)


MUTATIONS = [
    M("pin-elements", "📌️", ELEMENTS, "Pin elements", "Elemente fixieren", [F("ids", L("str"), minItems=1), F("reason", "str")], 8191),
    M("unpin-elements", "🔓️", ELEMENTS, "Unpin elements", "Fixierung lösen", [F("ids", L("str"), minItems=1)], 8191),
    creating("spot", "🎯️", SHEETS, "Spot", "spot", "spot", "Höhenkote"),
    setting("spot", "🏹️", SHEETS, "Spot", "spot", "Höhenkote", ("on", "kind")),
    deleting("spot", "💨️", SHEETS, "spot", "Höhenkote"),
    creating("detail", "✏️", SHEETS, "DetailItem", "detail", "detail item", "Detailelement"),
    setting("detail", "🖍️", SHEETS, "DetailItem", "detail item", "Detailelement", ("on",)),
    deleting("detail", "🧽️", SHEETS, "detail item", "Detailelement"),
    creating("view-template", "🧩️", SHEETS, "ViewTemplate", "view_template", "view template", "Ansichtsvorlage"),
    setting("view-template", "🎨️", SHEETS, "ViewTemplate", "view template", "Ansichtsvorlage"),
    deleting("view-template", "🗑️", SHEETS, "view template", "Ansichtsvorlage"),
    creating("view-filter", "🔎️", SHEETS, "ViewFilter", "view_filter", "view filter", "Ansichtsfilter"),
    setting("view-filter", "🔬️", SHEETS, "ViewFilter", "view filter", "Ansichtsfilter"),
    deleting("view-filter", "🧹️", SHEETS, "view filter", "Ansichtsfilter"),
    M("set-element-override", "👁️", SHEETS, "Change element graphics", "Elementdarstellung ändern", [F("view", "str"), F("element", "str")] + SIX),
    M("set-view-category-override", "🙈️", SHEETS, "Change category graphics of a view", "Kategoriedarstellung der Ansicht ändern", [F("view", "str"), F("category", "ViewCategory")] + SIX),
    M("set-view-filter-override", "🫥️", SHEETS, "Change filter graphics of a view", "Filterdarstellung der Ansicht ändern", [F("view", "str"), F("filter", "str")] + SIX + ORDER),
    M("set-template-category-override", "🥽️", SHEETS, "Change category graphics of a template", "Kategoriedarstellung der Vorlage ändern", [F("template", "str"), F("category", "ViewCategory")] + SIX),
    M("set-template-filter-override", "🩻️", SHEETS, "Change filter graphics of a template", "Filterdarstellung der Vorlage ändern", [F("template", "str"), F("filter", "str")] + SIX + ORDER),
    creating("line-style", "〰️", SHEETS, "LineStyle", "line_style", "line style", "Linienstil"),
    setting("line-style", "✒️", SHEETS, "LineStyle", "line style", "Linienstil"),
    deleting("line-style", "🚫️", SHEETS, "line style", "Linienstil"),
    M("set-object-style", "🖋️", SHEETS, "Change object style", "Objektstil ändern", [F("category", "ViewCategory"), F("style", "ObjectStyle", "n")]),
    creating("scope-box", "📦️", SHEETS, "ScopeBox", "scope_box", "scope box", "Bereichsrahmen"),
    setting("scope-box", "🗳️", SHEETS, "ScopeBox", "scope box", "Bereichsrahmen"),
    deleting("scope-box", "🧰️", SHEETS, "scope box", "Bereichsrahmen"),
    creating("revision-cloud", "☁️", SHEETS, "RevisionCloud", "revision_cloud", "revision cloud", "Revisionswolke"),
    setting("revision-cloud", "🌩️", SHEETS, "RevisionCloud", "revision cloud", "Revisionswolke"),
    deleting("revision-cloud", "🌤️", SHEETS, "revision cloud", "Revisionswolke"),
    creating("keynote", "🔑️", COORDINATION, "Keynote", "keynote", "keynote", "Schlüsselnotiz"),
    setting("keynote", "🗝️", COORDINATION, "Keynote", "keynote", "Schlüsselnotiz"),
    deleting("keynote", "⛔️", COORDINATION, "keynote", "Schlüsselnotiz"),
    M("set-element-keynote", "🏷️", COORDINATION, "Assign keynote", "Schlüsselnotiz zuweisen", [ID(), F("keynote", "str", "n")]),
    creating("foundation-type", "🧱️", TYPES, "FoundationType", "foundation_type", "foundation type", "Fundamenttyp"),
    setting("foundation-type", "⚒️", TYPES, "FoundationType", "foundation type", "Fundamenttyp"),
    deleting("foundation-type", "🪨️", TYPES, "foundation type", "Fundamenttyp"),
    creating("foundation", "⚓️", BUILDING, "Foundation", "foundation", "foundation", "Fundament"),
    setting("foundation", "🔩️", BUILDING, "Foundation", "foundation", "Fundament"),
    deleting("foundation", "🪓️", BUILDING, "foundation", "Fundament"),
    creating("terrain", "⛰️", BUILDING, "Terrain", "terrain", "terrain", "Gelände"),
    setting("terrain", "🏔️", BUILDING, "Terrain", "terrain", "Gelände"),
    deleting("terrain", "🌋️", BUILDING, "terrain", "Gelände"),
    M("edit-terrain-points", "📍️", BUILDING, "Edit terrain points", "Geländepunkte bearbeiten", [ID(), F("upsert", L("Point3"), "v"), F("remove", L("Point2"), "v")]),
    creating("building-pad", "🟫️", BUILDING, "BuildingPad", "building_pad", "building pad", "Gebäudeplatte"),
    setting("building-pad", "🛠️", BUILDING, "BuildingPad", "building pad", "Gebäudeplatte"),
    deleting("building-pad", "🚜️", BUILDING, "building pad", "Gebäudeplatte"),
]

CHANGED_MUTATIONS = {
    "set-project-info": [F(f["name"], f["type"], "o", **f["b"]) for f in ADDED_FIELDS["Project"]],
    "set-site": [F("georeference", "Georeference", "a")],
    "set-material": [F("cut_hatch", "str", "a"), F("surface_hatch", "str", "a")],
    "set-view": [F(f["name"], f["type"], "a", **f["b"]) for f in ADDED_FIELDS["View"]],
    "set-viewport": [F("detail_number", "str", "a")],
    "set-stair": [F("winders", "u32", "o", minimum=0, maximum=8)],
}

LABELS = {
    "id": ("Id", "Id"),
    "ids": ("Elements", "Elemente"),
    "reason": ("Reason", "Begründung"),
    "name": ("Name", "Name"),
    "element": ("Element", "Element"),
    "position": ("Position", "Position"),
    "offset": ("Label offset", "Beschriftungsversatz"),
    "slope_format": ("Slope format", "Neigungsformat"),
    "style": ("Style", "Stil"),
    "shape": ("Geometry", "Geometrie"),
    "line_style": ("Line style", "Linienstil"),
    "order": ("Order", "Reihenfolge"),
    "scale": ("Scale 1:n", "Massstab 1:n"),
    "detail": ("Detail level", "Detailgrad"),
    "phase": ("Phase", "Phase"),
    "top": ("Top (m)", "Oberkante (m)"),
    "cut_height": ("Cut height (m)", "Schnitthöhe (m)"),
    "bottom": ("Bottom (m)", "Unterkante (m)"),
    "categories": ("Categories", "Kategorien"),
    "rules": ("Rules", "Regeln"),
    "view": ("View", "Ansicht"),
    "category": ("Category", "Kategorie"),
    "filter": ("Filter", "Filter"),
    "template": ("View template", "Ansichtsvorlage"),
    "hidden": ("Hidden", "Ausgeblendet"),
    "halftone": ("Halftone", "Halbton"),
    "line_weight": ("Line weight (pen 1–9)", "Strichstärke (Stift 1–9)"),
    "colour": ("Colour", "Farbe"),
    "pattern": ("Pattern", "Muster"),
    "weight": ("Pen 1–9", "Stift 1–9"),
    "building": ("Building", "Gebäude"),
    "origin": ("Origin", "Ursprung"),
    "rotation": ("Rotation (rad)", "Drehung (rad)"),
    "width": ("Width (m)", "Breite (m)"),
    "depth": ("Depth (m)", "Tiefe (m)"),
    "on": ("Host", "Träger"),
    "revision": ("Revision", "Revision"),
    "boundary": ("Boundary", "Umriss"),
    "arc": ("Arc size (mm)", "Bogengrösse (mm)"),
    "code": ("Code", "Code"),
    "text": ("Text", "Text"),
    "parent": ("Parent keynote", "Übergeordnete Notiz"),
    "keynote": ("Keynote", "Schlüsselnotiz"),
    "length": ("Length (m)", "Länge (m)"),
    "material": ("Material", "Material"),
    "storey": ("Storey", "Geschoss"),
    "foundation_type": ("Foundation type", "Fundamenttyp"),
    "support": ("Support", "Auflager"),
    "top_offset": ("Top offset (m)", "Versatz oben (m)"),
    "site": ("Site", "Grundstück"),
    "points": ("Survey points", "Vermessungspunkte"),
    "contour_interval": ("Contour interval (m)", "Höhenlinienabstand (m)"),
    "upsert": ("Added or moved points", "Neue oder verschobene Punkte"),
    "remove": ("Removed points", "Entfernte Punkte"),
    "terrain": ("Terrain", "Gelände"),
    "elevation": ("Elevation (m)", "Höhe (m)"),
    "thickness": ("Thickness (m)", "Dicke (m)"),
    "batter": ("Batter (run per rise)", "Böschung (Weite je Höhe)"),
    "projection_weight": ("Projection pen", "Ansichtsstift"),
    "cut_weight": ("Cut pen", "Schnittstift"),
    "number": ("Project number", "Projektnummer"),
    "client": ("Client", "Bauherrschaft"),
    "address": ("Address", "Adresse"),
    "status": ("Status", "Status"),
    "issue_date": ("Issue date (YYYY-MM-DD)", "Ausgabedatum (JJJJ-MM-TT)"),
    "units": ("Project units", "Projekteinheiten"),
    "pen_widths": ("Pen widths (mm)", "Stiftbreiten (mm)"),
    "georeference": ("Georeference", "Georeferenz"),
    "cut_hatch": ("Cut hatch", "Schnittschraffur"),
    "surface_hatch": ("Surface hatch", "Oberflächenschraffur"),
    "section_box": ("Section box", "Schnittbox"),
    "scope_box": ("Scope box", "Bereichsrahmen"),
    "callout": ("Callout", "Ausschnittmarke"),
    "detail_number": ("Detail number", "Detailnummer"),
    "winders": ("Winders", "Wendelstufen"),
}
