"""🏷️ Labels the section hatch and fill style options and replaces undeclared or incompatible Shooting input widgets."""
import json
from pathlib import Path

ANY = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"

def texts(rows):
    return {value: {"en": en, "de": de} for value, en, de in rows}

OPTIONS = {
    "hatch": texts([("none", "None", "Keine"), ("solid", "Solid", "Vollfläche"), ("lines", "Lines", "Linien"), ("cross", "Crossed lines", "Kreuzschraffur")]),
    "fillStyle": texts([("shaded", "Shaded", "Schattiert"), ("flat", "Flat", "Flach"), ("tones", "Tones", "Tonstufen")]),
}

def settle(node, name=""):
    if isinstance(node, list):
        for item in node:
            settle(item)
        return
    if not isinstance(node, dict):
        return
    ui = node.get("x-semio-ui")
    if isinstance(ui, dict):
        if name in OPTIONS and "enum" in node:
            ui["options"] = OPTIONS[name]
        if ui.get("widget") in ("number", "object"):
            del ui["widget"]
        elif ui.get("widget") == "color" and node.get("type") == "string":
            ui["widget"] = "text"
    for key, value in node.items():
        settle(value, key)

for path in [ANY / "🔣️.json", *sorted((ANY / "🧬️mutations").glob("*/🧬️schema/🔣️.json"))]:
    before = path.read_text(encoding="utf-8")
    document = json.loads(before)
    settle(document)
    after = json.dumps(document, indent=2, ensure_ascii=False) + "\n"
    if after != before and json.loads(before) != document:
        path.write_bytes(after.encode())
        print(path.relative_to(ANY))
