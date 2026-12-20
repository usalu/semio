"""Independent oracle of the bounded deferral of `sealedExplicitActionV1`: reads worlds from a JSON file, prints the expected verdict of every world (action, probed, drifted, notice)."""
import itertools, json, sys


def verdict(w, rules):
    now, promoted = w["now"], w["now"] - w["age"]
    hard = w["restarted"] or w["current"] or w["age"] >= rules["aged"]
    stage = w["stage"]
    if stage and not hard and w["age"] < rules["reuse"]:
        return {"action": "run", "probed": False, "drifted": bool(w["recorded"]), "notice": False}
    urgent = hard or stage
    since = None if w["since"] is None else w["since"]
    wait = rules["settle"] if w["recorded"] else rules["notice"]
    if not urgent and since is not None and since < wait:
        return {"action": "run", "probed": False, "drifted": bool(w["recorded"]), "notice": False}
    if not w["drifted"]:
        return {"action": "run", "probed": True, "drifted": False, "notice": False}
    quiet_for = rules["stageSettle"] if stage else rules["settle"]
    bound = rules["stageDefer"] if stage else rules["defer"]
    overdue = bool(w["recorded"]) and w["driftedFor"] is not None and w["driftedFor"] >= bound
    quiet = w["quiet"] >= quiet_for
    promote = w["current"] or ((hard or overdue or quiet) and not w["blocked"])
    return {"action": "promote" if promote else "run", "probed": True, "drifted": True, "notice": not promote}


def worlds(rules):
    out = []
    for age in (0, rules["reuse"], rules["aged"] - 1, rules["aged"]):
        for since in (None, 0, rules["settle"], rules["notice"]):
            for recorded in (False, True):
                if since is None and recorded:
                    continue
                for stage in (False, True):
                    for blocked in (False, True):
                        for drifted in (False, True):
                            for quiet in (0, rules["stageSettle"], rules["settle"]):
                                for driftedFor in ((None,) if not recorded else (None, 0, rules["stageDefer"] - 1, rules["stageDefer"], rules["defer"] - 1, rules["defer"])):
                                    out.append({"now": 10_000_000_000_000, "age": age, "since": since, "recorded": recorded, "stage": stage, "blocked": blocked, "drifted": drifted, "quiet": quiet, "driftedFor": driftedFor, "restarted": False, "current": False})
    out.append({"now": 10_000_000_000_000, "age": 5, "since": 0, "recorded": True, "stage": False, "blocked": False, "drifted": True, "quiet": 0, "driftedFor": rules["defer"], "restarted": False, "current": True})
    out.append({"now": 10_000_000_000_000, "age": 5, "since": 0, "recorded": True, "stage": False, "blocked": False, "drifted": True, "quiet": 0, "driftedFor": 0, "restarted": True, "current": False})
    return out


if __name__ == "__main__":
    data = json.load(open(sys.argv[1], encoding="utf8"))
    rules = data["rules"]
    rows = worlds(rules) if len(sys.argv) > 2 and sys.argv[2] == "generate" else [row["world"] for row in data["worlds"]]
    print(json.dumps({"rules": rules, "worlds": [{"world": w, "expect": verdict(w, rules)} for w in rows]}, ensure_ascii=False, sort_keys=True))
