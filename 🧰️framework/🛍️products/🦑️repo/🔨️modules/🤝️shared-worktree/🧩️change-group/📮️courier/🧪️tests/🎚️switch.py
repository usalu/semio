"""🔮️ Oracle of the courier switch: the mode the text of the switch states, `off` for everything else."""
import json, pathlib

data = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🎚️switch.json").read_text(encoding="utf8"))
for case in data["cases"]:
    try:
        found = json.loads(case["source"]) if case["source"] is not None else None
    except ValueError:
        found = None
    mode = found.get("mode") if isinstance(found, dict) else None
    assert (mode if mode in ("observe", "take") else "off") == case["mode"], case["name"]
print("courier switch vectors hold")
