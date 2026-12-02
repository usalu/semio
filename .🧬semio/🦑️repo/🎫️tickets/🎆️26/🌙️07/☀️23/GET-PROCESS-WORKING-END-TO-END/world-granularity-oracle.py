"""🎯️ Check the renderer's neutral sub-element selection vectors."""
import json
import re
import sys


with open(sys.argv[1], encoding="utf-8") as file:
    vectors = json.load(file)
for case in vectors["cases"]:
    mode, selection = case["granularity"], case["selection"]
    prefix_to_id = {
        instance.get("interactionId", instance["id"]) + "." + mode + ".": instance["id"]
        for instance in vectors["instances"]
        if instance.get("componentPickable", True)
    }

    def decode(target):
        for prefix, instance in prefix_to_id.items():
            match = re.fullmatch(re.escape(prefix) + r"(0|[1-9][0-9]*)", target)
            if match:
                index = int(match[1])
                if index < 2**53:
                    return instance, index
        return None

    matches = [decoded for target in selection["ids"] if (decoded := decode(target))]
    active = matches[0][0] if matches else None
    result = {"activeObjectId": active, "componentIds": [index for instance, index in matches if instance == active]}
    if hover := decode(next(iter(selection.get("hoveredIds", [])), "")):
        result["hoveredComponent"] = {"objectId": hover[0], "mode": mode, "id": hover[1]}
    assert result == case["expected"], result
print(f"{len(vectors['cases'])} sub-element selection vectors passed")
