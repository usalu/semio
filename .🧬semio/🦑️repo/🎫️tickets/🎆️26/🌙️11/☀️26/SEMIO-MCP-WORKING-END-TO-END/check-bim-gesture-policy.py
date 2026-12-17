import json
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / "bim-gesture-policy.json").read_text(encoding="utf-8"))
manifest = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["manifest"]
assert manifest["pluginId"] == "bim"
app, = (app for app in manifest["apps"] if app["id"] == fixture["appId"])
actual = sorted(
    (action["id"], action["semantics"].get("audience"), action["inPalette"])
    for action in app["actions"] if action["id"] in fixture["actions"]
)
print(json.dumps(actual))
assert actual == [(name, fixture["audience"], fixture["inPalette"]) for name in sorted(fixture["actions"])]
