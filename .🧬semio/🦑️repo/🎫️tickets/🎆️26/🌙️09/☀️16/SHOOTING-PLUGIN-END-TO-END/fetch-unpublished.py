"""🚚️ Lists the files below some folders that exist on a peer machine but not here, and with --apply places the peer's exact bytes. Never overwrites. Usage: fetch-unpublished.py <origin> [--apply] <folder>…"""
import base64, hashlib, json, os, re, subprocess, sys, time

origin, apply = sys.argv[1], "--apply" in sys.argv
folders = [a for a in sys.argv[2:] if a != "--apply"]
QUIET_MINUTES = 10
SKIP = re.compile(r"(^|/)(target|node_modules|dist|\.git|\.cache|🗑️generated|🤖️generated)(/|$)|📦️packages/.*/Cargo\.lock$|\.(log|tmp|swp)$")

def call(verb, request):
    done = subprocess.run(["repo", "--language=en", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True)
    for line in done.stdout.split("\n"):
        if line.startswith('{"ok"'):
            answer = json.loads(line)
            if not answer["ok"]:
                sys.exit(f"{verb} refused: {line[:400]}")
            return answer["result"]
    sys.exit(f"{verb} gave no answer: {done.stdout[-300:]} {done.stderr[-300:]}")

queue, missing, young = list(folders), [], []
while queue:
    batch, queue = queue[:200], queue[200:]
    result = call("listing", {"dirs": batch})
    queue += result.get("rest", [])
    for row in result["rows"]:
        for name, kind, size, changed in row.get("entries") or []:
            path = f"{row['dir']}/{name}"
            if SKIP.search(path):
                continue
            if kind == "d":
                queue.append(path)
            elif kind == "f" and not os.path.exists(path):
                (missing if time.time() - changed / 1000 > QUIET_MINUTES * 60 else young).append((path, size, changed / 1000))
for path, size, changed in missing:
    print("MISSING", time.strftime("%H:%M", time.localtime(changed)), int(size), path)
for path, size, changed in young:
    print("STILL EDITED", time.strftime("%H:%M", time.localtime(changed)), int(size), path)
print(len(missing), "missing here,", len(young), "edited in the last", QUIET_MINUTES, "minutes")
if apply:
    placed, wanted = 0, [path for path, _, _ in missing]
    while wanted:
        batch, wanted = wanted[:16], wanted[16:]
        result = call("read", {"paths": batch})
        wanted += result.get("rest", [])
        for row in result.get("rows") or result.get("files") or []:
            encoded = row.get("base64") or row.get("bytes") or row.get("data")
            if not isinstance(encoded, str):
                print("UNREAD", json.dumps(row, ensure_ascii=False)[:200])
                continue
            data, digest = base64.b64decode(encoded), row.get("sha256")
            if digest and hashlib.sha256(data).hexdigest() != digest:
                print("DAMAGED", row["path"])
                continue
            os.makedirs(os.path.dirname(row["path"]), exist_ok=True)
            try:
                with open(row["path"], "xb") as out:
                    out.write(data)
                placed += 1
            except FileExistsError:
                print("ARRIVED", row["path"])
    print(placed, "placed")
