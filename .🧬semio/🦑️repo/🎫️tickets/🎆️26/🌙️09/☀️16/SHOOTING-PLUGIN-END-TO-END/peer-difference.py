"""⚖️ Compares the source files below some folders with a peer machine by size and lists what differs, exists only there or only here. Usage: peer-difference.py <origin> <folder>…"""
import json, os, re, subprocess, sys, time

origin, folders = sys.argv[1], sys.argv[2:]
SOURCE = re.compile(r"\.(rs|toml|ts|tsx|json|semio|proto|graphql|wit|sql)$|Cargo\.lock$")
SKIP = re.compile(r"(^|/)(target|node_modules|dist|\.git|\.cache|🗑️generated|🤖️generated|🎫️tickets)(/|$)")

def listing(folders):
    done = subprocess.run(["repo", "--language=en", "fleet", "mesh", "call", origin, "listing", "--input=-", "--json"], input=json.dumps({"dirs": folders}, ensure_ascii=False), capture_output=True, text=True)
    for line in done.stdout.split("\n"):
        if line.startswith('{"ok"'):
            answer = json.loads(line)
            if answer["ok"]:
                return answer["result"]
            sys.exit(line[:400])
    sys.exit((done.stdout + done.stderr)[-400:])

queue, counted = list(folders), 0
stamp = lambda seconds: time.strftime("%d %H:%M", time.localtime(seconds))
while queue:
    batch, queue = queue[:200], queue[200:]
    result = listing(batch)
    queue += result.get("rest", [])
    for row in result["rows"]:
        there = {name: (kind, size, changed / 1000) for name, kind, size, changed in row.get("entries") or []}
        here = set(os.listdir(row["dir"])) if os.path.isdir(row["dir"]) else set()
        for name, (kind, size, changed) in there.items():
            path = f"{row['dir']}/{name}"
            if SKIP.search(path):
                continue
            if kind == "d":
                queue.append(path)
            elif SOURCE.search(name):
                counted += 1
                if not os.path.exists(path):
                    print("ONLY THERE", stamp(changed), int(size), path)
                elif os.path.getsize(path) != size:
                    print("DIFFERS", "there", stamp(changed), int(size), "here", stamp(os.path.getmtime(path)), os.path.getsize(path), path)
        for name in here - set(there):
            path = f"{row['dir']}/{name}"
            if there and not SKIP.search(path) and (os.path.isdir(path) or SOURCE.search(name)):
                print("ONLY HERE", stamp(os.path.getmtime(path)), path)
print(counted, "files compared")
