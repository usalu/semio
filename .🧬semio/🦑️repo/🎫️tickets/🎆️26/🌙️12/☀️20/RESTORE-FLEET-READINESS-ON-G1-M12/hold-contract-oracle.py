"""🧪 Evaluate synthetic publication-hold fixtures without accessing a replica."""

import copy
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("hold-contract.cases.json").read_text(encoding="utf-8"))
assert fixture["version"] == 1 and fixture["cases"]
results = []
for case in fixture["cases"]:
    state = copy.deepcopy(case["initial"])
    for action in case["actions"]:
        op = action["op"]
        if op == "hold":
            state["hold"] = True
        elif op == "release":
            state["hold"] = False
        elif op == "rebaseline-done":
            state["rebaseline"] = False
        elif op == "restart":
            pass
        elif op == "receive":
            state["files"][action["path"]] = action["value"]
        else:
            assert op in ("put", "delete", "reassert", "stage")
            event = {"kind": op, "path": action["path"]}
            if op != "delete":
                event["value"] = action["value"]
            if op == "put":
                state["files"][action["path"]] = action["value"]
            elif op == "delete":
                state["files"].pop(action["path"], None)
            state["pending" if state["hold"] else "events"].append(event)
    assert state == case["expected"], case["id"]
    results.append({"id": case["id"], "hold": state["hold"], "pending": len(state["pending"]), "events": len(state["events"])})
print(json.dumps({"model": "synthetic", "results": results}, separators=(",", ":")))
