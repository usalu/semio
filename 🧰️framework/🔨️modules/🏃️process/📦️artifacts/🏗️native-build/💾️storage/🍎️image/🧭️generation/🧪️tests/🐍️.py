import json,sys

schema=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]
rule=schema["Rule"]["const"]
aside_rule=schema["AsideRule"]["const"]

def mount(generation):
    return "" if generation == 0 else "%s%d" % (rule["directorySuffix"], generation)

def plan(case):
    state = {}
    highest = -1
    for event in case["events"]:
        if event["type"] == "opened":
            for key in state:
                if state[key]["state"] == "current":
                    state[key]["state"] = "draining"
            state[event["generation"]] = {"state": "current", "capacity": event.get("capacityBytes", 0)}
            highest = max(highest, event["generation"])
        else:
            state.pop(event["generation"], None)
    gens = sorted(state)
    currents = [g for g in gens if state[g]["state"] == "current"]
    current = currents[-1] if currents else None
    draining = [g for g in gens if state[g]["state"] == "draining"]
    mounts = {str(g): mount(g) for g in gens}
    holders = case["holders"]
    free = [g for g in draining if holders.get(str(g), 0) == 0]
    if free:
        action = {"kind": "retire", "generation": free[0]}
    else:
        align = rule["alignBytes"]
        cap = case["capBytes"] // align * align
        want = max(align, -(-case["wantBytes"] // align) * align)
        capacity = min(cap, want)
        if current is None and not draining:
            action = {"kind": "open", "generation": highest + 1, "capacityBytes": capacity}
        elif current is not None and state[current]["capacity"] > case["capBytes"] and len(draining) < rule["maximumDraining"]:
            action = {"kind": "open", "generation": highest + 1, "capacityBytes": capacity}
        else:
            action = {"kind": "none"}
    return {"current": current, "draining": draining, "mounts": mounts, "action": action}

def aside(case):
    live = set()
    for event in case["events"]:
        if event["type"] == "opened":
            live.add(event["generation"])
        else:
            live.discard(event["generation"])
    out = []
    for name in case["names"]:
        prefix = case["leaf"] + "."
        if not name.startswith(prefix):
            continue
        tail = name[len(prefix):]
        if any(tail.startswith(kind + "-") for kind in aside_rule["kinds"]):
            out.append(name)
        elif tail.startswith("g") and tail[1:].isdigit() and int(tail[1:]) not in live:
            out.append(name)
    return sorted(out)

def retire(case):
    i = case["input"]
    if not i["exists"]:
        return "gone"
    if i["lanes"] > 0 or i["openFiles"] or i["compilers"] or i["leased"]:
        return "held"
    return "detach" if i["mounted"] else "remove"


corpus = json.load(open(sys.argv[2], encoding="utf8"))
print(json.dumps({"plans": [plan(case) for case in corpus["cases"]], "asides": [aside(case) for case in corpus["asides"]], "retirements": [retire(case) for case in corpus["retirements"]]}))
