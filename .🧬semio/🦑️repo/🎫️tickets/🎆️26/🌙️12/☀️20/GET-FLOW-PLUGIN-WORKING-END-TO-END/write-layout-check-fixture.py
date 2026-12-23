"""🧫️ Writes the language-neutral layout-check fixture of the DAG model: `write-layout-check-fixture.py <fixture.json>`."""
import json, sys

def port(id, abbreviation, name, **extra):
    return {"id": id, "label": abbreviation, "abbreviation": abbreviation, "code": abbreviation[:2].upper(), "fullName": name, **extra}

def node(id, name, abbreviation, kind, **extra):
    return {"id": id, "name": name, "abbreviation": abbreviation, "icon": "🔢️", "x": 0.0, "y": 0.0, **extra, **kind}

def facts(title_de, outputs=None, inputs=None, **extra):
    en, de = {}, {"title": title_de, "fullTitle": title_de}
    for locale, target in (("en", en), ("de", de)):
        for side, ports in (("inputs", inputs or {}), ("outputs", outputs or {})):
            if ports:
                target[side] = {key: {**value["common"], **value.get(locale, {})} for key, value in ports.items()}
        for key, value in extra.items():
            target[key] = value[locale] if isinstance(value, dict) and "en" in value else value
    return {"en": en, "de": de}

number = {"common": {"type": "number", "value": "1234.5678"}, "en": {"name": "Sum", "default": "0"}, "de": {"name": "Summe", "default": "0"}}
listed = {"common": {"type": "list", "itemCount": 12000, "value": "[1, 2, 3, 4, 5, 6]", "cardinality": "*"}, "en": {"name": "Items"}, "de": {"name": "Einträge"}}
typed = {"common": {"type": "text", "value": "A long sentence that a person typed into the note", "typed": True}, "en": {"name": "Text"}, "de": {"name": "Zeichenkette"}}
first = {"common": {"type": "number"}, "en": {"name": "First summand", "default": "0"}, "de": {"name": "Erster Summand", "default": "0"}}
second = {"common": {"type": "number"}, "en": {"name": "Second summand"}, "de": {"name": "Zweiter Summand"}}

cases = [
    {"name": "operator", "node": node("add", "Add", "Add", {"kind": "computation", "inputs": [port("a", "A", "First summand"), port("b", "B", "Second summand")], "outputs": [port("sum", "Σ", "Sum")]}),
     "facts": facts("Addieren", outputs={"sum": number}, inputs={"a": first, "b": second}, summary={"en": "Adds two numbers", "de": "Addiert zwei Zahlen"}, category="Math")},
    {"name": "operator-long", "node": node("expl", "Explode Brep Into Faces And Edges", "Explode", {"kind": "computation", "variadic_inputs": True, "variadic_outputs": True, "inputs": [port("shape", "Shp", "Boundary representation"), port("tolerance", "Tol", "Linear tolerance")], "outputs": [port("faces", "F", "Faces"), port("edges", "E", "Edges"), port("vertices", "V", "Vertices")]}),
     "facts": facts("Begrenzungsflächenmodell in Flächen und Kanten zerlegen", outputs={"faces": listed, "edges": listed, "vertices": number})},
    {"name": "operator-error", "node": node("div", "Divide", "Div", {"kind": "computation", "inputs": [port("a", "A", "Dividend"), port("b", "B", "Divisor")], "outputs": [port("q", "Q", "Quotient")]}), "status": "error",
     "facts": facts("Dividieren", error={"en": {"message": "Division by zero at item 3 of the divisor list", "short": "Div by 0"}, "de": {"message": "Division durch null beim dritten Eintrag der Divisorliste", "short": "Div. durch 0"}})},
    {"name": "operator-computing", "node": node("run", "Solve", "Slv", {"kind": "computation", "inputs": [port("x", "X", "Input")], "outputs": [port("y", "Y", "Output")]}), "status": "computing", "facts": facts("Lösen")},
    {"name": "operator-blocked", "node": node("blk", "Join", "Join", {"kind": "computation", "inputs": [port("x", "X", "Input")], "outputs": [port("y", "Y", "Output")]}), "status": "blocked", "facts": facts("Verbinden")},
    {"name": "function-call", "node": node("call", "Call Facade Layout", "Call", {"kind": "computation", "inputs": [port("w", "W", "Width"), port("h", "H", "Height")], "outputs": [port("r", "R", "Result")]}), "facts": facts("Funktion Fassadenraster aufrufen", shape="call", outputs={"r": typed})},
    {"name": "loop", "node": node("loop", "Repeat", "Loop", {"kind": "computation", "inputs": [port("n", "N", "Count"), port("body", "Fn", "Body")], "outputs": [port("acc", "Acc", "Accumulator")]}), "facts": facts("Wiederholen", shape="loop", outputs={"acc": listed})},
    {"name": "artifact-read", "node": node("rd", "Read Artifact", "Read", {"kind": "computation", "inputs": [], "outputs": [port("art", "Art", "Artifact")]}), "facts": facts("Artefakt lesen", shape="artifactRead", control={"kind": "text", "value": "drawings/ground-floor.plan"})},
    {"name": "artifact-create", "node": node("cr", "Create Artifact", "New", {"kind": "computation", "inputs": [port("art", "Art", "Artifact"), port("name", "Nm", "Name")], "outputs": [port("ref", "Ref", "Reference")]}), "facts": facts("Artefakt erstellen", shape="artifactCreate")},
    {"name": "artifact-update", "node": node("up", "Update Artifact", "Upd", {"kind": "computation", "inputs": [port("ref", "Ref", "Reference"), port("value", "Val", "Value")], "outputs": []}), "facts": facts("Artefakt aktualisieren", shape="artifactUpdate")},
    {"name": "variable", "node": node("var", "Variable", "Var", {"kind": "computation", "inputs": [port("set", "Set", "New value")], "outputs": [port("get", "Get", "Value")]}), "facts": facts("Variable", shape="variable", control={"kind": "text", "value": "storeys"}, outputs={"get": number})},
    {"name": "switch", "node": node("sw", "Toggle", "Tgl", {"kind": "computation", "inputs": [], "outputs": [port("on", "On", "State")]}), "facts": facts("Schalter", control={"kind": "switch", "value": "true"}, outputs={"on": {"common": {"type": "boolean", "value": "true"}}})},
    {"name": "colour", "node": node("col", "Colour", "Col", {"kind": "computation", "inputs": [], "outputs": [port("c", "C", "Colour")]}), "facts": facts("Farbe", control={"kind": "colour", "value": "#ff344f"}, outputs={"c": {"common": {"type": "colour", "value": "#ff344f"}}})},
    {"name": "date", "node": node("date", "Date", "Date", {"kind": "computation", "inputs": [], "outputs": [port("d", "D", "Date")]}), "facts": facts("Datum", control={"kind": "date", "value": "2026-12-22"}, outputs={"d": {"common": {"type": "date", "value": "2026-12-22"}}})},
    {"name": "slider", "node": node("sl", "Width", "Wdt", {"kind": "slider", "min": 0.0, "max": 100.0, "step": 0.01, "value": 42.25, "output": port("out", "Out", "Value")}), "facts": facts("Breite", outputs={"out": number})},
    {"name": "select", "node": node("se", "Material", "Mat", {"kind": "select", "options": ["Reinforced concrete C30/37", "Steel"], "selected": 0, "output": port("out", "Out", "Choice")}), "facts": facts("Baustoff")},
    {"name": "note", "node": node("no", "Note", "Note", {"kind": "note", "text": "The façade module is 1.35 m wide and repeats across every storey of the tower.", "output": port("out", "Txt", "Text")}), "facts": facts("Notiz", outputs={"out": typed})},
    {"name": "image", "node": node("im", "Image", "Img", {"kind": "image", "src": "", "output": port("out", "Img", "Picture")}), "facts": facts("Bild")},
    {"name": "preview-empty", "node": node("pe", "Preview", "View", {"kind": "preview", "content": {"variant": "empty"}, "input": port("in", "In", "Value")}), "facts": facts("Vorschau")},
    {"name": "preview-scalar", "node": node("ps", "Preview", "View", {"kind": "preview", "content": {"variant": "scalar", "text": "3.141592653589793"}, "input": port("in", "In", "Value")}), "facts": facts("Vorschau")},
    {"name": "preview-tree", "node": node("pt", "Preview", "View", {"kind": "preview", "content": {"variant": "tree", "json": {"name": "tower", "storeys": [1, 2, 3], "material": {"grade": "C30/37", "density": 2500}}}, "expanded": ["material"], "input": port("in", "In", "Value")}), "facts": facts("Vorschau")},
    {"name": "preview-image", "node": node("pi", "Preview", "View", {"kind": "preview", "content": {"variant": "image", "src": ""}, "input": port("in", "In", "Value")}), "facts": facts("Vorschau")},
    {"name": "action", "node": node("ac", "Bake Geometry", "Bake", {"kind": "action", "label": "Bake", "input": port("in", "In", "Geometry")}), "facts": facts("Geometrie übernehmen", control={"en": {"kind": "button", "value": "Bake"}, "de": {"kind": "button", "value": "Übernehmen"}})},
    {"name": "export", "node": node("ex", "Export", "Exp", {"kind": "export", "label": "Export", "format": "ifc", "input": port("in", "In", "Model")}), "facts": facts("Exportieren")},
    {"name": "cluster", "node": node("cl", "Structural Grid", "Grid", {"kind": "cluster", "inputs": [port("o", "O", "Origin"), port("s", "S", "Spacing")], "outputs": [port("g", "G", "Grid")]}), "facts": facts("Tragwerksraster", cluster={"nodes": [[0.05, 0.1, 0.25, 0.3], [0.4, 0.5, 0.25, 0.3], [0.7, 0.2, 0.25, 0.3]]}, outputs={"g": listed})},
    {"name": "screen", "node": node("sc", "Screen", "Scr", {"kind": "screen", "input": port("in", "In", "Media")}), "facts": facts("Bildschirm")},
    {"name": "app-instance", "node": node("ai", "Sketch Pad", "Skt", {"kind": "appInstance", "instanceId": "i1", "pluginId": "draw", "appId": "sketch", "inputs": [port("in", "In", "Source")], "outputs": [port("out", "Out", "Drawing")]}), "facts": facts("Skizzenblock")},
    {"name": "extension-missing", "node": node("gone", "Offset Curve", "Ofs", {"kind": "computation", "inputs": [port("curve", "Crv", "Curve", resolved=False), port("distance", "D", "Distance", resolved=False)], "outputs": [port("out", "Out", "Result", resolved=False)]}),
     "facts": facts("Kurve versetzen", error={"en": {"message": "extension missing: draw", "short": "extension missing", "persistent": True}, "de": {"message": "Erweiterung fehlt: draw", "short": "Erweiterung fehlt", "persistent": True}})},
    {"name": "bare", "node": node("bare", "Untitled", "Unt", {"kind": "computation", "inputs": [], "outputs": []}), "facts": {"en": {}, "de": {}}},
]

zooms = [0.05, 0.08, 0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.38, 0.4, 0.42, 0.45, 0.5, 0.55, 0.58, 0.6, 0.62, 0.7, 0.75, 0.78, 0.8, 0.82, 0.9, 1.0, 1.25, 1.45, 1.5, 1.55, 1.75, 2.0, 2.5, 2.7, 2.75, 2.8, 3.0, 3.5, 4.0, 5.0, 6.0, 8.0]
json.dump({"zooms": zooms, "cases": cases}, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False, indent=1)
