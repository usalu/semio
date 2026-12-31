"""🔮️ Independent oracle of the gate vectors (standard library): plans, blames and judges the same cases as the TypeScript gate."""
import json
import posixpath
import re
import sys

POLICY = json.load(open(sys.argv[2], encoding="utf-8"))["definitions"]["GatePolicy"]["const"]


def classify(members, present):
    typescript, importers_of, rust = [], [], []
    for path in sorted(set(members)):
        parts = path.split("/")
        extension = posixpath.splitext(path)[1]
        if set(parts) & set(POLICY["ignoredSegments"]):
            continue
        if extension in POLICY["rustExtensions"] or parts[-1] == POLICY["rustManifest"]:
            rust.append(path)
        elif extension in POLICY["typescriptExtensions"]:
            typescript.append(path)
            if path not in present:
                importers_of.append(path)
        elif extension in POLICY["dataExtensions"] and not set(parts) & set(POLICY["documentSegments"]):
            importers_of.append(path)
    return {"typescript": typescript, "importersOf": importers_of, "rust": rust}


def plan(case):
    present, facts = set(case["present"]), case["facts"]
    query = classify(case["members"], present)
    paths = {p for p in query["typescript"] if p in present}
    for member in query["importersOf"]:
        paths.update(facts["importers"].get(member, []))
    checks = [{"id": "typecheck", "kind": "typecheck", "paths": sorted(paths), "scope": []}] if paths else []
    crates = {row["name"]: row for row in facts["crates"]}
    wanted = {facts["owners"][p] for p in query["rust"] if p in facts["owners"]}
    wanted |= {d for name in list(wanted) for d in crates[name]["dependents"]}
    for workspace in sorted({crates[n]["workspace"] for n in wanted}):
        rows = [crates[n] for n in wanted if crates[n]["workspace"] == workspace]
        checks.append({"id": "cargo:" + workspace, "kind": "cargo", "paths": sorted(r["manifest"] for r in rows), "scope": sorted(r["directory"] for r in rows)})
    return query, checks


def inside(path, directory):
    return directory == "" or path.startswith(directory + "/")


def blame(check, members, path):
    if path in members:
        return "member"
    if check["kind"] == "typecheck":
        return "referrer" if path else "elsewhere"
    return "referrer" if any(inside(path, d) for d in check["scope"]) else "elsewhere"


def verdict(state):
    def answer(kind, reason, problems=(), cause=None):
        return {"kind": kind, "reason": reason, "problems": list(problems), **({"cause": cause} if cause else {})}

    if state["changed"]:
        return answer("stale", "stale")
    local = state.get("local")
    members, red, other, open_checks = set(state["members"]), [], list(local["elsewhere"]) if local else [], []
    for check in state["checks"]:
        result = state["results"].get(check["id"])
        if result is None:
            open_checks.append(check["id"])
            continue
        unknown = False
        for error in result["errors"]:
            who = blame(check, members, error["path"])
            if who == "member" or who == "referrer" and state["green"].get(error["path"]) is True:
                red.append(error)
            else:
                other.append(error)
                unknown = unknown or who == "referrer" and error["path"] not in state["green"]
        if unknown or result["blocked"]:
            open_checks.append(check["id"])
    if red:
        return answer("red", "red", red + other)
    if not open_checks and local and "unread" in local:
        return answer("unchecked", "uncheckedTaxonomy", other, "refused")
    if not open_checks:
        return answer("passed", "passedElsewhere" if other else "passed" if state["checks"] or local else "nothing", other)
    if not state["expired"]:
        return None
    cause = next((state["causes"][c] for c in open_checks if c in state["causes"]), "timeout")
    return answer("unchecked", "unchecked" + "".join(w.title() for w in cause.split("-")), other, cause)


def answer_verdict(case):
    result, code = case["result"], case["result"].get("exitCode")
    if code not in (0, POLICY["failedExitCodes"][case["kind"]]):
        return "unchecked"
    if case["kind"] == "typecheck":
        clean = re.search(r"^typecheck: passed,", result["tail"], re.M)
        failed = re.search(r"^typecheck: FAILED, (\d+) errors, (\d+) declaration drifts", result["tail"], re.M)
        shown = [m.group(1) for m in re.finditer(r"^(.+?)\(\d+,\d+\): error ", result["tail"], re.M)]
        if code == 0:
            return "passed" if clean and not shown else "unchecked"
        if not failed or not shown or int(failed.group(1)) > len(shown):
            return "unchecked"
        return "red" if set(shown) & set(case["members"]) else "unchecked"
    if (code == 0) == bool(result["errors"]):
        return "unchecked"
    root = posixpath.commonpath(list(case["scope"]))
    if any(posixpath.join(root, e["file"]) in case["members"] for e in result["errors"].values()):
        return "red"
    return "passed" if set(case["scope"].values()) <= set(result["built"]) else "unchecked"


vectors = json.load(open(sys.argv[1], encoding="utf-8"))
failures = []
for case in vectors["plan"]:
    if plan(case) != (case["query"], case["checks"]):
        failures.append(["plan", case["id"], plan(case)])
for case in vectors["blame"]:
    if blame(case["check"], set(case["members"]), case["path"]) != case["blame"]:
        failures.append(["blame", case["id"]])
for case in vectors["verdict"]:
    if verdict(case["state"]) != case["verdict"]:
        failures.append(["verdict", case["id"], verdict(case["state"])])
for case in vectors["answer"]:
    if answer_verdict(case) != case["verdict"]:
        failures.append(["answer", case["id"], answer_verdict(case)])
json.dump({"cases": sum(len(rows) for rows in vectors.values()), "failures": failures}, sys.stdout, ensure_ascii=False)

