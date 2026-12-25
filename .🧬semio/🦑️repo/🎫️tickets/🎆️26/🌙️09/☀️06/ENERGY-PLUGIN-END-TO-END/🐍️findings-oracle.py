"""Independent reproduction of the run-findings fixture. `--write` fills the expected values, else it verifies."""
import json, pathlib, re, sys

root = pathlib.Path(__file__).resolve()
while not (root / "✏️s").is_dir():
    root = root.parent
energy = root / "✏️s/🔌️plugins/🔋️energy"
fixture_path = energy / "🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️interaction/🗂️catalogue/🚨️findings/🧪️tests/🧫️fixtures/🔣️.json"
kernel = (energy / "🔨️modules/⚡️simulation/⚙️engine/🌰️kernel/🧾️coverage/🦀️.rs").read_text()
TEXTS = {code: {"en": en, "de": de} for code, en, de in re.findall(r'^\s*\("([a-z0-9-]+)", "((?:[^"\\]|\\.)*)", "((?:[^"\\]|\\.)*)"\),$', kernel, re.M)}

W = {
    "en": dict(weather="No weather file: the run used synthetic weather.", output="Requested output variable is not published.", ignored="Ignored", approximated="Approximated", one="object", many="objects", selects="selects", of="of", add="Add objects", to="to the selection", missing="Not found in the model", none="No findings"),
    "de": dict(weather="Keine Wetterdatei: Der Lauf verwendete synthetisches Wetter.", output="Angeforderte Ausgabevariable wird nicht veröffentlicht.", ignored="Ignoriert", approximated="Angenähert", one="Objekt", many="Objekte", selects="wählt", of="von", add="Objekte", to="zur Auswahl hinzufügen", missing="Im Modell nicht gefunden", none="Keine Befunde"),
}

def index(model):
    named = {"zones": {}, "surfaces": {}, "output_variables": {}}
    for family, key in (("zones", "zones"), ("surfaces", "surfaces")):
        for row in model[key]:
            named[family].setdefault(row["name"], []).append((family[:-1], str(row["id"])))
    for position, row in enumerate(model["outputVariables"]):
        for name in (f'{row["name"]} [{row["key"]}]', row["name"]):
            named["output_variables"].setdefault(name, []).append(("outputVariable", f"o{position}"))
    by_id = {pick[1]: pick for family in ("zones", "surfaces") for picks in named[family].values() for pick in picks}
    return named, by_id

def picks(model, collection, text):
    named, by_id = index(model)
    for family in (collection, "zones"):
        if family in named and text in named[family]:
            return named[family][text]
    anywhere = [pick for family in ("zones", "surfaces", "output_variables") for pick in named[family].get(text, [])]
    if anywhere:
        return anywhere
    if re.fullmatch(r"#[0-9]+( \+ #[0-9]+)*", text):
        ids = re.findall(r"[0-9]+", text)
    else:
        tail = re.search(r" #([0-9]+)$", text) if not text.startswith("#") else None
        ids = [tail.group(1)] if tail else []
    return [by_id[i] for i in ids if i in by_id]

def size(batch):
    return len(json.dumps([{"granularity": g, "id": i} for g, i in batch], separators=(",", ":"), ensure_ascii=False).encode())

def push(out, words, label, description, chosen, max_bytes):
    batches = []
    for pick in chosen:
        if batches and size(batches[-1] + [pick]) <= max_bytes:
            batches[-1].append(pick)
        else:
            batches.append([pick])
    shown = len(batches[0]) if batches else 0
    if len(batches) > 1:
        description += f' · {words["selects"]} 1–{shown} {words["of"]} {len(chosen)}'
    out.append({"label": label, "description": description, "targets": [i for _, i in batches[0]] if batches else None, "additive": False})
    for batch in batches[1:]:
        label = f'{words["add"]} {shown + 1}–{shown + len(batch)} {words["of"]} {len(chosen)} {words["to"]}'
        out.append({"label": label, "description": "", "targets": [i for _, i in batch], "additive": True})
        shown += len(batch)

def rows(model, case, language):
    words = W[language]
    found = []
    if case["syntheticWeather"]:
        found.append((words["weather"], "approximated", []))
    for note in case["notes"]:
        text = TEXTS.get(note["code"], {}).get(language, note["code"])
        found.append((text, "ignored" if note["ignored"] else "approximated", [(e, picks(model, note.get("collection"), e)) for e in note["entities"]]))
    if case["ignoredOutputs"]:
        found.append((words["output"], "ignored", [(e, picks(model, "output_variables", e)) for e in case["ignoredOutputs"]]))
    if not found:
        return [{"label": words["none"], "description": "", "targets": None, "additive": False}]
    out = []
    for text, treatment, entities in found:
        description = words[treatment]
        if entities:
            description += f' · {len(entities)} {words["one" if len(entities) == 1 else "many"]}'
        push(out, words, text, description, list(dict.fromkeys(p for _, ps in entities for p in ps)), case["maxBytes"])
        for label, chosen in entities:
            push(out, words, f"↳ {label}", "" if chosen else words["missing"], chosen, case["maxBytes"])
    return out

MODEL = {
    "zones": [{"id": 1, "name": "Office #2"}, {"id": 2, "name": "Lab"}, {"id": 3, "name": "Büro"}],
    "surfaces": [{"id": 4, "name": "Wand Süd", "zoneId": 2}, {"id": 5, "name": "Lab", "zoneId": 1}],
    "outputVariables": [{"name": "Zone Foo", "key": "*"}, {"name": "Zone Foo", "key": "Lab"}],
}
TARGETS = [(None, "Office #2"), (None, "Lab"), ("surfaces", "Lab"), ("zones", "Lab"), ("airflow_network", "Büro"), (None, "Wand Süd"), (None, "Büro #4"), (None, "Office #2 #3"), (None, "#4 + #5"), (None, "#99"), (None, "Nobody"), (None, "Zone Foo [Lab]"), (None, "Zone Foo")]
LISTS = [
    dict(name="empty", syntheticWeather=False, notes=[], ignoredOutputs=[], maxBytes=512),
    dict(name="run", syntheticWeather=True, ignoredOutputs=["Zone Foo [Lab]", "Zone Bar"], maxBytes=512, notes=[
        dict(code="zone-multiplier", ignored=False, collection="zones", entities=["Office #2", "Lab"]),
        dict(code="surface-multiplier", ignored=True, collection="surfaces", entities=["Lab", "Gone"]),
        dict(code="people", ignored=False, collection="people", entities=["Büro #4"]),
        dict(code="adjacency-pair", ignored=True, collection="adjacency_pairs", entities=["#4 + #5"]),
    ]),
    dict(name="batched", syntheticWeather=False, ignoredOutputs=[], maxBytes=70, notes=[dict(code="zone-floor-area-flag", ignored=True, collection="zones", entities=["Office #2", "Lab", "Büro"])]),
]

expected = {
    "model": MODEL,
    "targets": [{"collection": c, "text": t, "expected": [i for _, i in picks(MODEL, c, t)]} for c, t in TARGETS],
    "lists": [{**case, "en": rows(MODEL, case, "en"), "de": rows(MODEL, case, "de")} for case in LISTS],
}
if "--write" in sys.argv:
    fixture_path.write_text(json.dumps(expected, ensure_ascii=False, indent=2) + "\n")
else:
    assert json.loads(fixture_path.read_text()) == expected, "fixture differs from the oracle"
assert all(code in TEXTS for case in LISTS for code in (n["code"] for n in case["notes"]))
print("ok", len(expected["targets"]), "targets,", len(expected["lists"]), "lists")
