import json, sys

SIDECAR = "🌐️remote-execution/🛰️sidecar/🟦️.ts"
ROLES = {(SIDECAR, "agent"): "build-agent", (SIDECAR, "scheduler"): "build-scheduler", (SIDECAR, "cache"): "build-cache", (SIDECAR, "health"): "compile-health", (SIDECAR, "graph"): "graph", (SIDECAR, "pool"): "pool", (SIDECAR, "ready"): "ready", (SIDECAR, "spool"): "spool", ("🔋️power/🛰️sidecar.ts", "sidecar"): "fleet-power", ("🖥️hosts/🛰️sidecar/🟦️.ts", "sidecar"): "fleet-host", ("🚑️healer/🟨️.mjs", "sidecar"): "fleet-mesh"}

def role(command):
    text = command.replace("\\", "/").replace('"', "")
    if "/repo replica run " in text + " ":
        return "replica"
    for (script, argument), name in ROLES.items():
        head, found, tail = text.partition("/" + script + " ")
        if found and tail.split(" ")[0] == argument and " -" not in head and any(word.split("/")[-1] in ("bun", "bun.exe") for word in head.split(" ")):
            return name
    return None

def others(rows, subjects, count):
    by = {r["pid"]: r for r in rows}
    def chain(r):
        seen = []
        while r is not None and r["pid"] not in seen:
            seen.append(r["pid"])
            yield r
            r = by.get(r["parent"])
    named = {r["pid"]: role(r["command"]) for r in rows}
    free = [r for r in rows if r["pid"] > 1 and not any(a["pid"] in subjects for a in chain(r))]
    parts, rest = {}, {}
    for r in free:
        owner = next((a for a in chain(r) if named[a["pid"]]), None)
        if owner is None:
            top = [a for a in chain(r) if a["pid"] > 1][-1]
            rest.setdefault(top["pid"], (top, []))[1].append(r)
        else:
            parts.setdefault((named[owner["pid"]], "own" if owner is r else "children"), []).append(r)
    total = lambda members: sum(m["memoryKilobytes"] for m in members)
    ranked = sorted(rest.values(), key=lambda g: (-total(g[1]), g[0]["pid"]))[:count]
    result = [{"pid": top["pid"], "megabytes": total(members) // 1024, "processes": len(members), "command": top["command"].split("/")[-1] if " " not in top["command"] else None} for top, members in ranked]
    for (name, part), members in parts.items():
        holders = [r for r in free if named[r["pid"]] == name]
        outer = [r["pid"] for r in holders if named.get(r["parent"]) != name]
        if total(members) // 1024:
            measure = "footprint" if all("nonresidentKilobytes" in m for m in members) else "resident"
            result.append({"pid": min(outer), "megabytes": total(members) // 1024, "processes": len(members), "command": f"role {name} · {part} · {measure}"})
    return sorted(result, key=lambda g: (-g["megabytes"], g["pid"], g["command"] or ""))

print(json.dumps([others(case["rows"], set(case["subjects"]), case["count"]) for case in json.load(sys.stdin)]))
