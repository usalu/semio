"""🔎 Lists source files under folders that another machine changed later than this one, with content differences. Usage: python3 compare-with-origin.py <origin> <since epoch seconds> <out dir> <folder…|--files=list>. Reads only; <out dir> receives the other versions and index.json."""
import base64, difflib, hashlib, json, os, subprocess, sys, time

origin, since, out, dirs = sys.argv[1], float(sys.argv[2]), sys.argv[3], sys.argv[4:]
def call(verb, body):
    done = subprocess.run(["repo", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(body), capture_output=True, text=True, timeout=90)
    return json.loads(done.stdout.strip().splitlines()[0])["result"]
files, count = [], 0
wanted = set(open(dirs[0][8:], encoding="utf-8").read().splitlines()) if dirs[0].startswith("--files=") else None
if wanted: dirs = sorted({os.path.dirname(path) for path in wanted})
while dirs:
    batch, dirs = dirs[:64], dirs[64:]
    answer = call("listing", {"dirs": batch})
    for row in answer["rows"]:
        for name, kind, size, modified in row.get("entries", []):
            path = f"{row['dir']}/{name}"
            if wanted is not None and path not in wanted: continue
            if kind == "d": dirs.append(path)
            else:
                count += 1
                if modified / 1000 > since and (not os.path.exists(path) or os.stat(path).st_size != size or modified / 1000 - os.stat(path).st_mtime > 1): files.append(path)
    dirs += answer.get("rest", [])
os.makedirs(out, exist_ok=True)
index = []
for start in range(0, len(files), 8):
    for row in call("read", {"paths": files[start:start + 8]})["rows"]:
        if "base64" not in row: print("unread", row); continue
        there, path = base64.b64decode(row["base64"]), row["path"]
        assert hashlib.sha256(there).hexdigest() == row["sha256"], path
        here = open(path, "rb").read() if os.path.exists(path) else None
        if there == here: continue
        name = hashlib.sha256(path.encode()).hexdigest()[:12]
        open(f"{out}/{name}", "wb").write(there)
        lines = [line for line in difflib.unified_diff((here or b"").decode(errors="replace").splitlines(), there.decode(errors="replace").splitlines(), lineterm="", n=0)][2:]
        plus, minus = sum(line[0] == "+" for line in lines), sum(line[0] == "-" for line in lines)
        stamp = lambda seconds: time.strftime("%d %H:%M", time.localtime(seconds))
        newer = here is None or row["mtimeMs"] / 1000 > os.stat(path).st_mtime
        index.append({"path": path, "file": name, "sha256": row["sha256"], "absent": here is None, "newer": newer, "plus": plus, "minus": minus, "here": None if here is None else hashlib.sha256(here).hexdigest()})
        print("absent" if here is None else "newer there" if newer else "NEWER HERE", stamp(row["mtimeMs"] / 1000), "-" if here is None else stamp(os.stat(path).st_mtime), f"+{plus} -{minus}", path)
json.dump(index, open(f"{out}/index.json", "w"), ensure_ascii=False)
print(count, "files there,", len(index), "differ")
