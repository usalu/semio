import json
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / "bim-removal-policy.json").read_text(encoding="utf-8"))
manifest = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["manifest"]
assert manifest["pluginId"] == "bim"
app, = (app for app in manifest["apps"] if app["id"] == fixture["appId"])
commands = {command["id"]: command["semantics"] for command in app["commands"] if command["id"] in fixture["commands"]}
assert set(commands) == set(fixture["commands"])
actual = [(name, rules["effects"]["destructive"], rules["policy"]["approval"]) for name, rules in sorted(commands.items())]
print(json.dumps(actual))
assert actual == [(name, True, fixture["approval"]) for name in sorted(fixture["commands"])]
