import json, re, sys

fixture = json.loads(sys.stdin.buffer.read().decode("utf-8"))
limits = fixture["limits"]
ansi = re.compile("\x1b\\[[0-9;]*m")


def block(prefix, message):
    text = message.get("rendered") or "error: " + message["message"]
    rows = [row for row in ansi.sub("", text).split("\n") if row.strip()]
    clipped = [row if len(row) <= limits["lineChars"] else row[: limits["lineChars"]] + "…" for row in rows]
    return prefix, clipped


def case(passes):
    blocks, printed, live, used, total = {}, [], {}, {}, 0
    for entry in passes:
        for attempt in entry["attempts"]:
            live[entry["pass"]] = []
            for value in attempt:
                message = value["message"]
                if not message["level"].startswith("error"):
                    continue
                unit = value["package_id"].split("#")[1] + " " + value["target"]["name"]
                prefix, rows = block("[%s] %s: " % (entry["pass"], unit), message)
                key = (unit, tuple(rows))
                if key not in blocks:
                    room = max(0, min(limits["unitLines"] - used.get(unit, 0), limits["totalLines"] - total))
                    kept = [prefix + row for row in rows[:room]]
                    used[unit] = used.get(unit, 0) + len(kept)
                    total += len(kept)
                    blocks[key] = (kept, len(rows) - len(kept))
                    printed.extend(kept)
                    if len(rows) > len(kept):
                        printed.append("[cargo] %d diagnostic line(s) not shown" % (len(rows) - len(kept)))
                live[entry["pass"]].append(key)
    current = [blocks[key] for key in blocks if any(key in keys for keys in live.values())]
    return {
        "printed": printed,
        "lines": [row for kept, _ in current for row in kept],
        "omitted": sum(omitted for _, omitted in current),
        "count": len(current),
    }


def admission(row):
    waited = any("[admission-tempfail] " in line for line in row["stderr"])
    broken = any(value["message"]["level"].startswith("error") for value in row["messages"])
    return waited and not broken and row["status"] == 101


print(json.dumps({"cases": [case(row["passes"]) for row in fixture["cases"]], "exits": [admission(row) for row in fixture["exits"]]}))
