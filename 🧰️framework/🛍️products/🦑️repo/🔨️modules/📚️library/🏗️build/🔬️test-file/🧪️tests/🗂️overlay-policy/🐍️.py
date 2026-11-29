"""Independent reading of the policy that judges a test file in a checkout, written from the documented rule and not from the TypeScript: the policy file of the checkout when it holds one, else the policy the tool ships; a policy that is not JSON or violates the closed top level of its schema (the schema of the checkout when it holds one, else the tool's) or names a condition kind the schema does not list is refused. usage: python 🐍️.py <fixture.json> <tool-policy.json> <tool-schema.json>; prints one answer per case as JSON."""
import copy
import json
import sys

KIND_PATH = ["definitions", "Policy", "properties", "needs", "properties", "conditions", "additionalProperties", "properties", "kind", "enum"]


def dig(value, path):
    for key in path:
        value = value[key]
    return value


def variant(staged, tool):
    if "raw" in staged:
        return staged["raw"]
    document = copy.deepcopy(tool)
    first = tool["needs"]["files"][0]
    document["needs"]["files"] = [first if row == "@tool-first" else row for row in staged["needs"]]
    document["needs"]["conditions"] = {**document["needs"]["conditions"], **staged["conditions"]}
    if staged.get("extra"):
        document["unexpected"] = True
    return json.dumps(document)


def schema_of(staged, schema):
    if staged.get("kinds") is None:
        return schema
    copied = copy.deepcopy(schema)
    dig(copied, KIND_PATH[:-1])["enum"] += staged["kinds"]
    return copied


def judge(case, tool, schema):
    staged = case["staged"]
    file = tool["needs"]["files"][0]["file"] if case["file"] == "@tool-first" else case["file"]
    effective = tool
    if staged is not None:
        try:
            effective = json.loads(variant(staged, tool))
        except ValueError:
            return {"refusal": "policy.invalid"}
        closed = schema_of(staged, schema)
        policy = closed["definitions"]["Policy"]
        if not isinstance(effective, dict) or set(effective) - set(policy["properties"]) or set(policy["required"]) - set(effective):
            return {"refusal": "policy.invalid"}
        kinds = dig(closed, KIND_PATH)
        if any(row["kind"] not in kinds for row in effective["needs"]["conditions"].values()):
            return {"refusal": "policy.invalid"}
    rows = [row for row in effective["needs"]["files"] if row["file"] == file]
    return {"need": rows[0] if rows else None}


fixture, tool, schema = (json.load(open(path, encoding="utf8")) for path in sys.argv[1:4])
print(json.dumps([judge(case, tool, schema) for case in fixture["cases"]]))
