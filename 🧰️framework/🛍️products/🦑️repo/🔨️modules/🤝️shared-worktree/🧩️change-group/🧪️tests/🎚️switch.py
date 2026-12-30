"""🔮️ Oracle of the guard switch: what a machine does by the text of the switch."""
import json, pathlib

data = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🎚️switch.json").read_text(encoding="utf8"))
for case in data["cases"]:
    try:
        found = json.loads(case["source"]) if case["source"] is not None else None
    except ValueError:
        found = None
    mode, machines = (found.get("mode"), found.get("machines")) if isinstance(found, dict) else (None, None)
    if mode == "hold" and isinstance(machines, list):
        verdict = "hold" if {"*", case["machine"]} & set(machines) else "observe"
    else:
        verdict = "observe" if mode == "observe" else "off"
    assert verdict == case["mode"], case["name"]
print("guard switch vectors hold")
