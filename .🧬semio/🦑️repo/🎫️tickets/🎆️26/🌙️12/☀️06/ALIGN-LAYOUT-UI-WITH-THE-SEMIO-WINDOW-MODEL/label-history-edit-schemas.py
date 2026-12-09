import json, os
M = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
A = "https://json.schemas.assets.semio-tech.com/s/layout/layout/artifact.json"
def ui(en, de, group, order, widget=None, role="value", **extra):
    u = {}
    if widget: u["widget"] = widget
    u["role"] = role
    u["label"] = {"en": en, "de": de}
    u.update(extra)
    u["group"] = group
    u["order"] = order
    return u
def p(t, en, de, group, order, widget=None, role="value", **extra):
    node = dict(t) if isinstance(t, dict) else {"type": t}
    node["x-semio-ui"] = ui(en, de, group, order, widget, role, **extra)
    return node
def ref(kind): return {"kind": kind}
index = lambda order: p({"type": ["integer", "null"], "minimum": 0}, "Index", "Index", "order", order, "stepper", description={"en": "Position in the list; empty appends at the end.", "de": "Position in der Liste; leer hängt am Ende an."}, step=1, precision=0)
def idp(kind, en, de, order=10): return p("string", en, de, "target", order, "reference", "target", ref=ref(kind))
def load(d):
    f = f"{M}/{d}/🧬️schema/🔣️.json"
    return f, json.load(open(f))
def save(f, s): open(f, "w").write(json.dumps(s, indent=2, ensure_ascii=False) + "\n")

f, s = load("📝️create-paragraph-style")
s["properties"]["style"] = {"$ref": "#/$defs/ParagraphStyle", "x-semio-ui": ui("Paragraph style", "Absatzformat", "record", 10)}
s["properties"]["index"] = index(20)
s["$defs"] = {"ParagraphStyle": {"title": "ParagraphStyle", "type": "object", "additionalProperties": False,
  "required": ["id","name","fontFamily","fontSize","fontWeight","leading","tracking","alignment"],
  "properties": {
    "id": p("string", "ID", "ID", "identity", 10, "text", description={"en": "Unique id of the style.", "de": "Eindeutige ID des Formats."}),
    "name": p("string", "Style name", "Formatname", "identity", 20, "text"),
    "fontFamily": p("string", "Font family", "Schriftfamilie", "type", 30, "text"),
    "fontSize": p("number", "Font size", "Schriftgrad", "type", 40, "stepper", unit="pt", step=0.5, precision=1),
    "fontWeight": p({"type": "integer", "minimum": 0}, "Font weight", "Schriftstärke", "type", 50, "stepper", description={"en": "CSS weight, e.g. 400 regular, 700 bold.", "de": "CSS-Stärke, z. B. 400 normal, 700 fett."}, step=100, precision=0),
    "leading": p("number", "Leading", "Zeilenabstand", "type", 60, "stepper", unit="pt", step=0.5, precision=1),
    "tracking": p("number", "Tracking", "Laufweite", "type", 70, "stepper", description={"en": "Letter spacing in thousandths of an em.", "de": "Zeichenabstand in Tausendstel Geviert."}, step=1, precision=0),
    "alignment": p("string", "Alignment", "Ausrichtung", "type", 80, "text"),
  }}}
save(f, s)

f, s = load("📖️create-parent-page")
s["properties"]["page"] = {"$ref": "#/$defs/ParentPage", "x-semio-ui": ui("Parent page", "Musterseite", "record", 10)}
s["properties"]["index"] = index(20)
s["$defs"] = {"ParentPage": {"title": "ParentPage", "type": "object", "additionalProperties": False,
  "required": ["id","name","width","height","layerIds","layers","frames"],
  "properties": {
    "id": p("string", "ID", "ID", "identity", 10, "text", description={"en": "Unique id of the parent page.", "de": "Eindeutige ID der Musterseite."}),
    "name": p("string", "Name", "Name", "identity", 20, "text"),
    "width": p("number", "Width", "Breite", "geometry", 30, "stepper", unit="mm", step=1, precision=1),
    "height": p("number", "Height", "Höhe", "geometry", 40, "stepper", unit="mm", step=1, precision=1),
    "layerIds": p({"type": "array", "items": {"type": "string"}}, "Layer order", "Ebenenreihenfolge", "content", 50, "reference", "target", ref=ref("layer")),
    "layers": p({"type": "array", "items": {"$ref": f"{A}#/$defs/Layer"}}, "Layers", "Ebenen", "content", 60, "hidden"),
    "frames": p({"type": "array", "items": {"$ref": f"{A}#/$defs/Frame"}}, "Frames", "Rahmen", "content", 70, "hidden"),
  }}}
save(f, s)

f, s = load("📓️create-spread")
s["properties"]["spread"] = {"$ref": "#/$defs/Spread", "x-semio-ui": ui("Spread", "Druckbogen", "record", 10)}
s["properties"]["index"] = index(20)
s["$defs"] = {"Spread": {"title": "Spread", "type": "object", "additionalProperties": False,
  "required": ["id","name","pageIds"],
  "properties": {
    "id": p("string", "ID", "ID", "identity", 10, "text", description={"en": "Unique id of the spread.", "de": "Eindeutige ID des Druckbogens."}),
    "name": p("string", "Name", "Name", "identity", 20, "text"),
    "pageIds": p({"type": "array", "items": {"type": "string"}}, "Pages", "Seiten", "content", 30, "reference", "target", ref=ref("page")),
  }}}
save(f, s)

f, s = load("📓️set-page-spread")
s["properties"]["id"] = idp("page", "Page", "Seite", 10)
s["properties"]["spreadId"] = idp("spread", "Spread", "Druckbogen", 20)
s["properties"]["index"] = index(30)
save(f, s)

f, s = load("📖️set-parent-page-content")
s["properties"]["id"] = idp("parentPage", "Parent page", "Musterseite", 10)
s["properties"]["layers"] = p(s["properties"]["layers"], "Layers", "Ebenen", "content", 20, "hidden")
s["properties"]["frames"] = p(s["properties"]["frames"], "Frames", "Rahmen", "content", 30, "hidden")
save(f, s)

f, s = load("📄️replace-document")
s["properties"]["document"] = p(s["properties"]["document"], "Document", "Dokument", "content", 10, "hidden")
save(f, s)
