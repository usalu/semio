"""🌐️ Language-agnostic check of every viewer-facing text the cad plugin ships as data: each `label`, `description`, `prompt` and label-item `text` of the model-definition assets (modelDefinition, typology, action, interaction, attribute, stat with its outputs, property, transformation) and of the extension components is a complete locale matrix, English and German both non-blank, and no plain string remains. A commit parameter named like a label that is a path expression (`{"kind": "path"}`) holds a value, not text.
Independent oracle for the Rust tests `every_interaction_text_carries_both_languages_and_no_blank_cell` and `every_label_and_description_carries_english_and_german`: standard-library `json` only, no code of the cad crates.
Run by path (`python3 🐍️.py`); exits non-zero with every defect listed. See `LocalizedLabel` (`🧰️framework/🔨️modules/🖱️ui/🌐️locale`)."""
import json
import pathlib
import sys

LOCALES = {"en", "de"}
TERMINOLOGIES = {"native", "reuse"}
TEXT_KEYS = {"label", "description", "prompt", "text"}
SUBSET = pathlib.Path(__file__).resolve().parents[5]
ASSETS = next(SUBSET.glob("*/*/*modelDefinitions"))
EXTENSIONS = pathlib.Path(__file__).resolve().parents[11] / "🧩️extensions"
EXPECTED = {
    "spatial.modelDefinition": 9,
    "spatial.typology": 64,
    "spatial.action": 120,
    "spatial.interaction": 94,
    "spatial.attribute": 87,
    "spatial.stat": 3,
    "spatial.property": 2,
    "spatial.transformation": 10,
}
defects = []
counts = {"texts": 0, "translated": 0, "files": 0}
kinds = {}


def check_text(where, value):
    if not isinstance(value, dict) or set(value) != TERMINOLOGIES:
        defects.append(f"{where}: not a complete terminology matrix: {value!r}")
        return
    cells = {}
    for terminology, row in value.items():
        if not isinstance(row, dict) or set(row) != LOCALES:
            defects.append(f"{where}.{terminology}: not exactly {sorted(LOCALES)}: {row!r}")
            return
        for locale, text in row.items():
            if not isinstance(text, str) or not text.strip():
                defects.append(f"{where}.{terminology}.{locale}: blank text")
            cells[(terminology, locale)] = text
    counts["texts"] += 1
    counts["translated"] += cells[("native", "en")] != cells[("native", "de")]


def walk(where, node, keys):
    if isinstance(node, dict):
        for key, child in node.items():
            if key in keys and not (isinstance(child, dict) and child.get("kind") == "path"):
                check_text(f"{where}.{key}", child)
            else:
                walk(f"{where}.{key}", child, keys)
    elif isinstance(node, list):
        for index, child in enumerate(node):
            walk(f"{where}[{index}]", child, keys)


for path in sorted(ASSETS.rglob("*.json")):
    spec = json.loads(path.read_text(encoding="utf8"))
    kind = spec.get("schema")
    counts["files"] += 1
    kinds[kind] = kinds.get(kind, 0) + 1
    if "label" not in spec:
        defects.append(f"{path.name}: the spec has no label")
    walk(path.name, spec, TEXT_KEYS)
for kind, expected in EXPECTED.items():
    if kinds.get(kind, 0) != expected:
        defects.append(f"{kinds.get(kind, 0)} {kind} assets found, expected {expected}")
for kind in sorted(set(kinds) - set(EXPECTED)):
    defects.append(f"{kinds[kind]} assets of the unchecked kind {kind}")
for path in sorted(EXTENSIONS.glob("*/🧩️component/🔣️.json")):
    component = json.loads(path.read_text(encoding="utf8"))
    counts["files"] += 1
    check_text(f"{path.parent.parent.name}.manifest.label", component["manifest"]["label"])
    for index, contribution in enumerate(component["manifest"]["topicContributions"]):
        check_text(f"{path.parent.parent.name}.topicContributions[{index}].payload.label", contribution["payload"]["label"])
    for index, contribution in enumerate(component["contributions"]["topicContributions"]):
        check_text(f"{path.parent.parent.name}.contributions.topicContributions[{index}].payload.label", contribution["payload"]["label"])
if counts["texts"] < 850 or counts["translated"] * 100 < counts["texts"] * 85:
    defects.append(f"{counts['translated']} of {counts['texts']} texts differ between en and de")
print(f"{counts['files']} files, {counts['texts']} texts, {counts['translated']} translated, {len(defects)} defects")
for defect in defects:
    print(defect)
sys.exit(1 if defects else 0)
