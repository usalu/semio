"""📋️ Writes the table of play's open light components in the best order for the next idle hours: each next one has the fewest crates that nobody has built yet; those whose component is built already come first. Usage: python3 -I next-pieces.py <output.md>"""
import json, os, sys

folder = os.path.expanduser("~/.local/share/semio/rce-logs/20261231/")
rows = lambda path: [json.loads(line) for line in open(path, encoding="utf8") if line.strip()]
closures = {row["component"]: set(row["names"]) for row in json.load(open("closures/whole.json"))}
last = {}
for row in rows(folder + "pool-taken.jsonl"):
    last[row["id"]] = row
pool = {row["id"]: row for row in rows(folder + "pool.jsonl")}
done = {"stdio-media"} | {row["piece"].split("-", 2)[2] for row in rows("finished-pieces.jsonl") if row["exit"] == 0 and row["piece"].startswith(("play-full-", "play-fix"))}
have = set().union(*(closures[name] for name in done))
rest = {row["id"].split("-", 2)[2] for row in json.load(open("rest-until-midday.json", encoding="utf8"))}
lines = {}
for row in [*rows("play-pieces.jsonl"), *pool.values()]:
    if row["id"].startswith(("play-full-", "play-fix")) and (row["id"] not in last or last[row["id"]]["state"] == "back" or last[row["id"]].get("why", "").startswith("after ")):
        name = row["id"].split("-", 2)[2]
        if name in closures and name not in done and name not in rest:
            lines[name] = row
watch = {"acoustic": "a file is missing on live; may be red", "energy": "a file is missing on live; may be red", "animate": "lock of the hub on live; may be red", "draw": "code never built", "stdio-mesh": "code never built", "stdio-cad": "held by remote-exec behind the trial play-pre-stdio-cad"}
order, free = [], set(lines)
while free:
    best = min(free, key=lambda name: (len(closures[name] - have), name))
    order.append((best, len(closures[best] - have)))
    have |= closures[best]
    free.remove(best)
with open(sys.argv[1], "w", encoding="utf8") as file:
    file.write(f"# 📋️ Play: the open light components in the best order for idle hours (1 January 2027)\n\n{len(done)} of 68 finished with descriptor: {', '.join(sorted(done))}.\n\n{len(rest)} rest because of XLSX until its author's work is on live: {', '.join(sorted(rest))}. Their lines lie in `rest-until-midday.json`.\n\n{len(order)} open, in this order. \"New\" = own crates nobody has built yet when its turn comes, after the ones above it.\n\n| # | Component | New | MB | Macs | Line | Mark |\n|---|---|---|---|---|---|---|\n")
    for number, (name, new) in enumerate(order, 1):
        row = lines[name]
        file.write(f"| {number} | {name} | {new} | {row['memory']} | {', '.join(one[3:] for one in row.get('only', []))} | {'in the pool' if row['id'] in pool else 'in play-pieces.jsonl'} | {watch.get(name, '')} |\n")
print(len(done), "done,", len(rest), "rest,", len(order), "open;", len(done) + len(rest) + len(order), "| new crates", sum(new for _, new in order), "|", sum(new <= 10 for _, new in order), "with at most ten")
