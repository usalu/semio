"""✋️ Independent model of the readiness decision with held stages: argv is the vectors and the readiness schema, stdout the decisions and the declared hold."""
import json
import sys


def stale_index(names, done, recent, held):
    stale = [i for i, name in enumerate(names) if name not in done]
    if not stale:
        return -1
    first = stale[0]
    forward = [i for i in stale if recent is not None and names[i] not in recent]
    chosen = forward[0] if forward else first
    return first if names[chosen] in held and first < chosen and names[first] not in held else chosen


def decide(names, row, policy):
    held, inflight, failure = row["held"], row["inflight"], row["failure"]
    index = stale_index(names, row["done"], row["recent"], held)
    result = lambda action, at, code=None, wait=0: {"action": action, "stageIndex": at, "code": code, "waitMilliseconds": wait}
    blocked = names[index] in held
    if inflight is not None:
        if not blocked:
            return result("run", index)
        if inflight in names:
            return result("run", names.index(inflight))
    if blocked:
        return result("wait", index, "stage-held", policy["heldPollMilliseconds"])
    if failure is not None and failure["stage"] == names[index] and failure["nextAttemptMs"] > row["now"]:
        return result("backoff", index, None, failure["nextAttemptMs"] - row["now"])
    return result("run", index)


with open(sys.argv[1], encoding="utf-8") as file:
    vectors = json.load(file)
with open(sys.argv[2], encoding="utf-8") as file:
    definitions = json.load(file)["definitions"]
policy = definitions["Policy"]["const"]
shape = definitions["HeldStage"]
assert shape["properties"]["stage"]["enum"] == [stage["name"] for stage in definitions["Stages"]["const"]] == vectors["stages"]
assert all(set(row) == set(shape["required"]) and all(row[key] in shape["properties"][key]["enum"] for key in row) for row in policy["held"])
assert all("{stage}" in definitions["Texts"]["const"][language]["stage-held"] and "{reason}" in definitions["Texts"]["const"][language]["stage-held"] for language in ("en", "de"))
print(json.dumps({"held": sorted(row["stage"] for row in policy["held"]), "decisions": [decide(vectors["stages"], row, policy) for row in vectors["cases"]]}))
