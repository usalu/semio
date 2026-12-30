import json
from pathlib import Path

cases = json.loads(Path(__file__).with_name("outline-cursor-vectors.json").read_text())
for case in cases:
    paths = []
    cost = 0

    def walk(prefix, width):
        global cost
        depth = len(prefix) + 1
        for slot in range(width):
            cost += depth
            if len(paths) == case["cap"] or depth > 33:
                return False
            path = prefix + (slot,)
            paths.append(path)
            if depth < case["depth"] and not walk(path, 1):
                return False
        cost += depth
        return True

    limited = not walk((), case["width"])
    assert (len(paths), limited, cost) == (case["rows"], case["limited"], case["cost"]), case["name"]
print(f"{len(cases)} independent Python recursion and work vectors passed")
