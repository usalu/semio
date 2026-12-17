import json
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
fixture = json.loads((ticket / "norm-handle-policy.json").read_text(encoding="utf-8"))
names = set(fixture["actions"])
failed = 0
for descriptor in fixture["descriptors"]:
    manifest = json.loads((root / descriptor["path"]).read_text(encoding="utf-8"))["manifest"]
    assert manifest["pluginId"] == descriptor["pluginId"]
    windows = 0
    for app in manifest["apps"]:
        for window in app.get("windowKinds", []):
            actions = {action["id"]: action for action in window.get("actions", [])}
            found = names.intersection(actions)
            if not found:
                continue
            assert found == names, (app["id"], window["id"], names - found)
            windows += 1
            camera = actions[fixture["semanticControl"]]
            assert camera["inPalette"] and camera["semantics"].get("audience") in (None, "agent")
            failed += sum(
                action["inPalette"] != fixture["inPalette"] or action["semantics"].get("audience") != fixture["audience"]
                for action in (actions[name] for name in found)
            )
    assert windows == descriptor["windows"], (descriptor["pluginId"], windows)
assert failed == 0, f"{failed} handle actions differ from the authored policy"
