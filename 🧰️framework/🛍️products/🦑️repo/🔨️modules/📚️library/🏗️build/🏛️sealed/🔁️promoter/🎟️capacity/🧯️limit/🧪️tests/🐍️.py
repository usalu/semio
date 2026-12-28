"""🧯️ Second implementation of the own limit of a publication."""
import json, pathlib, sys

table = json.loads((pathlib.Path(sys.argv[1]) / "limit.json").read_text(encoding="utf-8"))
rules, now = table["rules"], table["now"]

def retry(record, asked):
    if record is None or now - record["atMs"] >= rules["forgetMilliseconds"]:
        return ["full", 0]
    age = now - record["atMs"]
    if asked:
        return ["segmented", 0]
    if record["stops"] >= rules["maximumStops"]:
        return ["stopped", rules["forgetMilliseconds"] - age]
    wait = rules["retryAfterMilliseconds"] * 2 ** (record["stops"] - 1) - age
    return ["wait", wait] if wait > 0 else ["segmented", 0]

def tree(rows, root):
    seen, pending = set(), [root]
    while pending:
        pid = pending.pop()
        if pid in seen:
            continue
        seen.add(pid)
        pending += [child for child, parent, _ in rows if parent == pid]
    return sum(held for pid, _, held in rows if pid in seen)

print(json.dumps({
    "limits": [max(row["bookedMegabytes"], rules["floorMegabytes"]) + rules["marginMegabytes"] for row in table["machines"]],
    "retries": [retry(row["record"], row["asked"]) for row in table["retries"]],
    "trees": [tree(row["rows"], row["root"]) for row in table["trees"]],
}))
