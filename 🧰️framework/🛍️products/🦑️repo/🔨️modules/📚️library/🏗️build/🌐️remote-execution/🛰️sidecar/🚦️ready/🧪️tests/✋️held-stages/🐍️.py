"""✋️ Independent model of the readiness decision with held stages: argv is the vectors, the readiness schema, the hold schema and the delivered hold file; stdout the decisions of the cases, the rows and decision of every sequence step, and the delivered state of a fleet origin."""
import json
import re
import sys


def stale_index(names, done, recent, held):
    stale = [i for i, name in enumerate(names) if name not in done]
    if not stale:
        return -1
    first = stale[0]
    forward = [i for i in stale if recent is not None and names[i] not in recent]
    chosen = forward[0] if forward else first
    return first if names[chosen] in held and first < chosen and names[first] not in held else chosen


def decide(names, row, held, policy):
    inflight, failure = row["inflight"], row["failure"]
    index = stale_index(names, row["done"], row["recent"], held)
    result = lambda action, at, code=None, wait=0: {"action": action, "stageIndex": at, "code": code, "waitMilliseconds": wait}
    if index < 0:
        return result("mark", -1)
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


def passing(names, row, policy):
    passable = {entry["stage"] for entry in policy["held"] if entry["passable"]}
    passed = [name for name in row["held"] if name in passable and name != row["inflight"]]
    turn = {**row, "done": row["done"] + passed, "recent": None, "failure": None, "now": 0}
    return {"passed": passed, "expected": decide(names, turn, row["held"], policy)}


def proof(names, row, policy, degraded):
    index = names.index(row["stage"])
    passable = {entry["stage"] for entry in policy["held"] if entry["passable"]}
    waived = set()
    for held in row["held"]:
        blocked = {held, *degraded[held]["skips"]}
        if row["stage"] not in blocked:
            waived |= blocked
    required = [name for name in names[:index] if not (name in row["held"] and name in passable and name != row["stage"]) and not (name in waived and name not in row["done"])]
    return required if set(required) <= set(row["done"]) else None


def valid_file(text, shape):
    try:
        value = json.loads(text)
    except ValueError:
        return None
    if not isinstance(value, dict) or value.get("version") != 1 or not isinstance(value.get("holds"), dict):
        return None
    origin = re.compile(shape["Origin"]["pattern"])
    for name, hold in value["holds"].items():
        if name not in shape["HoldName"]["enum"] or set(hold) != {"reason", "released"} or hold["reason"] not in shape["Reason"]["enum"]:
            return None
        if not all(isinstance(item, str) and origin.fullmatch(item) for item in hold["released"]):
            return None
    return value["holds"]


def rows(stages, file, machine, shape, field):
    origin = None
    if machine is not None:
        try:
            origin = json.loads(machine).get(field)
        except ValueError:
            origin = None
    holds = None if file is None else valid_file(file, shape)

    def row(name):
        if machine is None:
            return ["released", "not-fleet"]
        if file is None:
            return ["held", "file-missing"]
        if holds is None:
            return ["held", "file-invalid"]
        if name not in holds:
            return ["held", "entry-missing"]
        if origin is None:
            return ["held", "origin-unknown"]
        return ["released", "released"] if origin in holds[name]["released"] else ["held", "held"]

    return {name: row(name) for name in stages}


def load(path):
    with open(path, encoding="utf-8") as file:
        return json.load(file)


vectors, ready, hold = load(sys.argv[1]), load(sys.argv[2])["definitions"], load(sys.argv[3])["definitions"]
policy, names = ready["Policy"]["const"], vectors["stages"]
assert names == [stage["name"] for stage in ready["Stages"]["const"]]
declared = [row["stage"] for row in policy["held"]]
stages = [name for name in names if name in declared]
assert set(stages) <= set(hold["HoldName"]["enum"])
assert sorted(stages) == sorted(ready["StageHold"]["properties"]["stage"]["enum"])
assert all(row["reason"] in ready["HeldStage"]["properties"]["reason"]["enum"] for row in policy["held"])
assert all("{stage}" in ready["Texts"]["const"][language]["stage-held"] and "{reason}" in ready["Texts"]["const"][language]["stage-held"] for language in ("en", "de"))
field = hold["Protocol"]["const"]["originField"]
sequences = []
for sequence in vectors["sequences"]:
    machine = None if sequence["machine"] is None else vectors["machines"][sequence["machine"]]
    steps = []
    for step in sequence["steps"]:
        state = rows(stages, None if step["file"] is None else vectors["files"][step["file"]], machine, hold, field)
        held = [name for name, row in state.items() if row[0] == "held"]
        turn = {"done": [name for name in names if name != "worker-status"], "inflight": None, "recent": None, "failure": step["failure"], "now": step["now"]}
        steps.append({"rows": state, "expected": decide(names, turn, held, policy)})
    sequences.append(steps)
with open(sys.argv[4], encoding="utf-8") as file:
    delivered = rows(stages, file.read(), vectors["machines"]["m05"], hold, field)
print(json.dumps({"decisions": [decide(names, row, row["held"], policy) for row in vectors["cases"]], "sequences": sequences, "delivered": delivered, "passing": [passing(names, row, policy) for row in vectors["passing"]], "proofs": [proof(names, row, policy, ready["DegradedPolicy"]["const"]["stages"]) for row in vectors["proofs"]]}))
