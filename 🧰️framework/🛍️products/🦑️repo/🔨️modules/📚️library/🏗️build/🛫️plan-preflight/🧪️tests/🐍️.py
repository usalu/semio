"""🛫 Independent oracle of the plan preflight: from {"cases": [...], "closures": [...]} on stdin it prints, per case, the verdict of its input and, per closure case, the tasks each root runs after, with exact integer arithmetic and no code shared with the implementation.
usage: python3 -I 🐍️.py < vectors.json"""
import json, re, sys

KINDS = {"host": 0, "artifact": 1, "lane": 2}


def growth(i, margin):
    drop = i["laneIncrementalBytes"] if i["incremental"] == "off" else 0
    held = i["laneBytes"] - drop
    expected = i["peakBytes"] if i["incremental"] == "on" else i["settledBytes"]
    if expected is None:
        return 0, drop, 0
    need = -(-max(0, expected - held) * (10000 + margin) // 10000)
    if need == 0:
        return 0, drop, 0
    short = max(0, need + i["floorBytes"] + i["reservedBytes"] - (i["freeBytes"] + drop))
    return need, drop, short


def verdict(case):
    margin, images, tasks = case["marginBasisPoints"], case["images"], case["tasks"]
    producers = {}
    for t in tasks:
        for p in t["produces"]:
            producers.setdefault(p, []).append(t["id"])
    seen, checked = set(), []
    for t in tasks:
        for lane in t["lanes"]:
            key = (lane["image"], lane["lane"])
            if key in seen or lane["image"] not in images:
                continue
            seen.add(key)
            img = images[lane["image"]]
            need, drop, short = growth({**lane, **{k: img[k] for k in ("freeBytes", "floorBytes", "reservedBytes")}}, margin)
            checked.append((t["id"], lane, img, need, drop, short))
    refusals, artifacts, reclaiming = [], 0, 0
    for t in tasks:
        if case["budgetMegabytes"] is not None and t["hostMegabytes"] > case["budgetMegabytes"]:
            refusals.append({"kind": "host", "task": t["id"], "needMegabytes": t["hostMegabytes"], "budgetMegabytes": case["budgetMegabytes"]})
        for need in t["requires"]:
            artifacts += 1
            if need["present"]:
                continue
            earlier = [p for p in producers.get(need["path"], []) if p != t["id"] and (t["after"] is None or p in t["after"])]
            if not earlier:
                refusals.append({"kind": "artifact", "task": t["id"], "path": need["path"]})
        for task, lane, img, need, drop, short in checked:
            if task != t["id"] or short == 0:
                continue
            derived = img["derivedBytes"] or 0
            if short <= derived + img["idleBytes"]:
                reclaiming += 1
                continue
            projected = lane["peakBytes"] if lane["incremental"] == "on" else lane["settledBytes"]
            refusals.append({
                "kind": "lane", "task": task, "lane": lane["lane"], "image": lane["image"], "projectedBytes": projected or 0,
                "needBytes": need, "availableBytes": max(0, img["freeBytes"] + drop - img["floorBytes"] - img["reservedBytes"]),
                "shortfallBytes": short - derived - img["idleBytes"], "derivedBytes": derived, "idleBytes": img["idleBytes"],
            })
    return {"ok": not refusals, "tasks": len(tasks), "lanes": len(checked), "artifacts": artifacts, "reclaiming": reclaiming, "refusals": refusals}


def closure(case):
    projects, edges = case["projects"], {}
    for e in case["dependencies"]:
        edges.setdefault(e["source"], []).append(e["target"])
    star = re.compile(r"[*{}?!]")

    def direct(task):
        project, target = task.split(":")
        found, unknown = set(), False

        def add(names, name):
            for n in names:
                if name in projects.get(n, {}):
                    found.add(n + ":" + name)

        for entry in projects.get(project, {}).get(target, []):
            if isinstance(entry, str):
                if star.search(entry):
                    unknown = True
                elif entry.startswith("^"):
                    add(edges.get(project, []), entry[1:])
                elif ":" in entry:
                    other, name = entry.split(":")[:2]
                    add([other], name)
                else:
                    add([project], entry)
            else:
                names = [entry["projects"]] if isinstance(entry.get("projects"), str) else list(entry.get("projects", []))
                if star.search(entry["target"]) or any(star.search(n) for n in names):
                    unknown = True
                    continue
                own = edges.get(project, []) if entry.get("dependencies") is True or "dependencies" in names else []
                selves = [project] if "self" in names or ("projects" not in entry and entry.get("dependencies") is not True) else []
                add(own + selves + [n for n in names if n not in ("self", "dependencies")], entry["target"])
        return found, unknown

    out = {}
    for root in case["roots"]:
        start = ":".join(root.split(":")[:2])
        seen, stack, unknown = set(), [start], False
        while stack:
            deps, bad = direct(stack.pop())
            unknown = unknown or bad
            for d in deps:
                if d not in seen and d != start:
                    seen.add(d)
                    stack.append(d)
        out[start] = None if unknown else sorted(seen)
    return out


if __name__ == "__main__":
    v = json.load(sys.stdin)
    print(json.dumps({"verdicts": [verdict(c) for c in v["cases"]], "closures": [closure(c) for c in v["closures"]]}))
