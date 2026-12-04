import json, sys

request = json.load(sys.stdin)
messages = json.load(open(request["schema"], encoding="utf-8"))["definitions"]["Messages"]["const"]
holder = request["fixture"]["holder"]


def fill(text, values):
    for key, value in values.items():
        text = text.replace("{" + key + "}", str(value))
    return text


def render(language, progress):
    text = fill(messages["blockerCommand"][language], {"pid": holder["pid"], "command": holder["command"], "heldSeconds": holder["heldSeconds"]})
    if progress is None:
        return text
    key = "blockerWorking" if "done" not in progress else "blockerCounted" if "total" not in progress else "blockerCountedOf"
    return text + fill(messages[key][language], {"phase": progress["phase"], "done": progress.get("done", 0), "total": progress.get("total", 0), "quietSeconds": progress["quietSeconds"]})


json.dump([{language: render(language, row["progress"]) for language in ("en", "de")} for row in request["fixture"]["rows"]], sys.stdout)
