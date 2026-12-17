"""🧮️ Independent oracle of the host store directory: reads only the language-agnostic rows and prints the plan of every fact and the verdict of every budget request."""
import json, sys

rows = json.load(open(sys.argv[1], encoding="utf8"))


def plan(facts):
    if facts["root"] == "other":
        return {"outcome": "refused", "actions": [], "refusal": "unsafe-root"}
    if facts["root"] == "absent":
        return {"outcome": "change", "actions": ["create-root"], "refusal": None}
    return {"outcome": "ready", "actions": [], "refusal": None}


print(json.dumps({"plans": [plan(facts) for facts in rows["facts"]], "budget": [row["requestBytes"] <= row["capacityBytes"] for row in rows["budget"]]}))
