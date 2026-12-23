"""Writes the shared fixture of typed values from the interaction assets; run from the CAD `✳️any` folder with `python3 -I`.
It states the names independently of the Rust and TypeScript tables and fails on any ambiguous or unreachable name."""
import glob, json, re, sys, unicodedata

NAMES = {
    "angle": ("Angle", "Winkel"), "breadth": ("Breadth", "Raumtiefe"), "capital": ("Capital", "Kapitell"), "clear": ("Clear height", "Lichte Höhe"),
    "count": ("Count", "Anzahl"), "depth": ("Depth", "Tiefe"), "diameter": ("Diameter", "Durchmesser"), "distance": ("Distance", "Abstand"),
    "divisions": ("Divisions", "Unterteilungen"), "eave": ("Eave height", "Traufhöhe"), "elevation": ("Elevation", "Höhenlage"), "factor": ("Factor", "Faktor"),
    "floorDepth": ("Floor build-up above", "Deckenaufbau darüber"), "footprint": ("Footprint", "Grundfläche"), "going": ("Going", "Auftritt"),
    "gvalue": ("g-value", "g-Wert"), "height": ("Height", "Höhe"), "insulation": ("Insulation", "Dämmung"), "length": ("Length", "Länge"),
    "level": ("Level", "Ebene"), "offset": ("Offset", "Versatz"), "overhang": ("Overhang", "Überstand"), "pitch": ("Pitch", "Neigung"),
    "pressure": ("Soil pressure", "Bodenpressung"), "projection": ("Projection", "Auskragung"), "radius": ("Radius", "Radius"), "ratio": ("Ratio", "Verhältnis"),
    "rise": ("Rise", "Steigung"), "sill": ("Sill height", "Brüstungshöhe"), "slab": ("Slab", "Decke"), "spacing": ("Spacing", "Achsabstand"),
    "steps": ("Steps", "Stufen"), "storeyHeight": ("Storey height", "Geschosshöhe"), "storeys": ("Storeys", "Geschosse"), "thickness": ("Thickness", "Dicke"),
    "uvalue": ("U-value", "U-Wert"), "width": ("Width", "Breite"),
}

def fold(text):
    text = text.lower().replace("ß", "ss")
    return "".join(c for c in unicodedata.normalize("NFD", text) if c.isalnum())

def names(field, event):
    suffix = event.removeprefix("set.")
    found = []
    for key in (field, suffix):
        if key in NAMES:
            found += list(NAMES[key])
            break
    if suffix in NAMES:
        found += list(NAMES[suffix])
    return [fold(name) for name in found + [suffix]]

def label(field, event):
    suffix = event.removeprefix("set.")
    return next((NAMES[key] for key in (field, suffix) if key in NAMES), (suffix, suffix))

def resolve(values, typed):
    typed = fold(typed)
    exact = [v["event"] for v in values if typed in v["names"]]
    found = exact or [v["event"] for v in values if any(name.startswith(typed) for name in v["names"])]
    return found

states, faults, keys, events = [], [], 0, 0
for path in sorted(glob.glob("📚️examples/🖼️assets/🏗️modelDefinitions/*/🕹️interactions/*.json")):
    spec = json.load(open(path))
    extra = spec.get("interaction", {})
    for state in spec["machine"]["states"]:
        rows = [r for r in extra.get("scalarEntry", []) if r["state"] == state["name"]]
        handlers = [h for h in state.get("on", []) if h["event"].startswith("set.")]
        ordered = [r["event"] for r in rows] + [h["event"] for h in handlers]
        if any(r["state"] == state["name"] for r in extra.get("lengthEntry", [])):
            ordered.append("set.length")
        ordered = list(dict.fromkeys(ordered))
        if not ordered:
            continue
        values = []
        for event in ordered:
            field = next((r["field"] for r in rows if r["event"] == event), "length" if event == "set.length" else event.removeprefix("set."))
            en, de = label(field, event)
            key = next((t["key"] for h in handlers if h["event"] == event for t in h["transitions"] if t.get("key")), None)
            values.append({"event": event, "field": field, "en": en, "de": de, "names": names(field, event), **({"key": key} if key else {})})
        for value in values:
            for typed in (value["en"], value["de"]):
                if resolve(values, typed) != [value["event"]]:
                    faults.append((spec["id"], state["name"], typed, resolve(values, typed)))
            keys += "key" in value
            events += 1
        states.append({"interaction": spec["id"], "state": state["name"], "values": [{k: v for k, v in value.items() if k != "names"} for value in values]})

cases = [
    {"typed": "width 1.2", "names": ["set.width", "set.height"], "event": "set.width", "value": 1.2},
    {"typed": "breite 1,2", "names": ["set.width", "set.height"], "event": "set.width", "value": 1.2},
    {"typed": "Breite 1,2", "names": ["set.width", "set.height"], "event": "set.width", "value": 1.2},
    {"typed": "b 1.2", "names": ["set.width", "set.height"], "event": "set.width", "value": 1.2},
    {"typed": "HOHE 3", "names": ["set.width", "set.height"], "event": "set.height", "value": 3},
    {"typed": "hoehe 3", "names": ["set.width", "set.height"], "ambiguous": [], "value": 3},
    {"typed": "bruestung 1", "names": ["set.sill"], "ambiguous": [], "value": 1},
    {"typed": "brustungshohe 0,9", "names": ["set.sill", "set.height"], "event": "set.sill", "value": 0.9},
    {"typed": "lichte hohe 2,5", "names": ["set.height", "set.width"], "fields": ["clear", "width"], "event": "set.height", "value": 2.5},
    {"typed": "u value 0,2", "names": ["set.uvalue", "set.gvalue"], "event": "set.uvalue", "value": 0.2},
    {"typed": "d 2", "names": ["set.depth", "set.distance"], "ambiguous": ["set.depth", "set.distance"], "value": 2},
    {"typed": "s -4", "names": ["set.spacing", "set.sill"], "ambiguous": ["set.spacing", "set.sill"], "value": -4},
    {"typed": "depth 2", "names": ["set.depth", "set.distance"], "event": "set.depth", "value": 2},
    {"typed": "colour 2", "names": ["set.width"], "ambiguous": [], "value": 2},
]
for case in cases:
    values = [{"event": e, "names": names((case.get("fields") or [None] * 9)[i] or e.removeprefix("set."), e)} for i, e in enumerate(case["names"])]
    found = resolve(values, case["typed"].rsplit(" ", 1)[0])
    want = [case["event"]] if "event" in case else case["ambiguous"]
    if found != want:
        faults.append(("case", case["typed"], found, want))

if faults:
    sys.exit("\n".join(map(str, faults)))
out = "✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🔢️typed-values/🔣️.json"
with open(out, "w") as file:
    file.write("{\n  \"$comment\": \"Typing a value by label or key, and the marked value. `cases` read a line against the values `names` (their context `fields` default to the event suffix); an empty `ambiguous` list means no value matches. `states` lists every `set.*` of every interaction state with its names.\",\n")
    file.write("  \"cases\": [\n" + ",\n".join("    " + json.dumps(c, ensure_ascii=False) for c in cases) + "\n  ],\n")
    file.write("  \"states\": [\n" + ",\n".join("    " + json.dumps(s, ensure_ascii=False) for s in states) + "\n  ]\n}\n")
print(len(states), "states", events, "values", keys, "keys")
