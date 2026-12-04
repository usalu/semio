"""🗺️ Check that the release inventory names every declared Process action and command."""
from collections import Counter
import json
from pathlib import Path
import re

TICKET = Path(__file__).resolve().parent
DESCRIPTOR = TICKET.parents[6] / "🌎️hub/🧩️compositions/🏭️process/🧩️component/🔣️.json"
INVENTORY = TICKET / "process-feature-acceptance-inventory.md"
ROLES = ("editor", "viewer")
SHORTCUT_SCENARIOS = {"editor": ("steps", "history", "world"), "viewer": ("viewer",)}


def check(manifest, inventory):
    apps = {app["role"]: app for app in manifest["apps"]}
    if len(manifest["apps"]) != len(ROLES) or set(apps) != set(ROLES) or manifest["commands"]:
        raise ValueError("Update the acceptance inventory for the declared Process surfaces and global commands")
    documented = {role: Counter() for role in ROLES}
    for line in inventory.splitlines():
        cells = line.split("|")
        if len(cells) != 5:
            continue
        role = cells[1].partition(" · ")[0].strip().lower()
        if role in documented:
            identifiers = re.findall(r"`([A-Za-z0-9][A-Za-z0-9._-]*)`", cells[2])
            if not identifiers or not cells[3].strip():
                raise ValueError(f"{role}: acceptance row must name declared IDs and evidence")
            documented[role].update(identifiers)
    counts = {}
    for role, app in apps.items():
        declared = Counter(item["id"] for kind in ("actions", "commands") for item in app[kind])
        missing = sorted((declared - documented[role]).elements())
        extra = sorted((documented[role] - declared).elements())
        if missing or extra:
            raise ValueError(f"{role}: missing declared IDs {missing}, excess inventory IDs {extra}")
        counts[role] = {kind: len(app[kind]) for kind in ("actions", "commands")}
    return counts


def check_shortcuts(manifest, scenarios):
    counts = {}
    for app in manifest["apps"]:
        role = app["role"]
        bindings = {binding["keys"].lower() for binding in app["keybindings"]}
        observed = {key.lower() for step in scenarios[role] for key in step.get("keys", [])}
        missing = sorted(bindings - observed)
        if missing:
            raise ValueError(f"{role}: declared shortcuts without browser input {missing}")
        counts[role] = len(bindings)
    return counts


if __name__ == "__main__":
    manifest = json.loads(DESCRIPTOR.read_text(encoding="utf-8"))["manifest"]
    counts = check(manifest, INVENTORY.read_text(encoding="utf-8"))
    scenarios = {role: [step for name in names for step in json.loads(
        (TICKET / f"process-actions-{name}.json").read_text(encoding="utf-8")
    )] for role, names in SHORTCUT_SCENARIOS.items()}
    keys = check_shortcuts(manifest, scenarios)
    print(f"Process descriptor and acceptance inventory agree: {json.dumps(counts)}")
    print(f"Declared shortcuts have role-specific browser input: {json.dumps(keys)}")
