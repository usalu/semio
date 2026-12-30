"""Validate the proposed issued-window handoff against the neutral contract."""
import json
from pathlib import Path
from jsonschema import Draft202012Validator
ticket = Path(__file__).parent
schema = json.loads((ticket / "defined-name-handoff.schema.json").read_text(encoding="utf-8"))
fixture = json.loads((ticket / "defined-name-handoff.json").read_text(encoding="utf-8"))
Draft202012Validator.check_schema(schema)
Draft202012Validator(schema).validate(fixture)
for case in fixture["cases"]:
    intent, host = case["intent"], case["host"]
    matches = [window for window in host["windows"] if window["id"] == intent["window"]]
    actual = (host["instance"] == intent["instance"] and host["revision"] == intent["revision"] and host["originWindow"] == intent["window"] and host["configWindow"] in (None, intent["window"]) and len(matches) == 1 and matches[0]["kind"] == "framework.window.table" and host["matchingNames"] == 1)
    assert actual == case["accepted"], case["name"]
print(len(fixture["cases"]), "handoff custody witnesses validated")
