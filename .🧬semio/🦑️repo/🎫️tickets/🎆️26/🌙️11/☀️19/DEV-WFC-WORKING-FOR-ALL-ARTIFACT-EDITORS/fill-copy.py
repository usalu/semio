"""🧩️ Fetches folders or files that are absent in a frozen copy from whichever machine has them. Usage: fill-copy.py <copy> <path>…   (paths as in the project; a folder is fetched whole)"""
import base64, concurrent.futures, hashlib, json, os, subprocess, sys
copy, wanted = sys.argv[1], sys.argv[2:]
ORIGINS = "g1-m21 g1-m14 g1-m10 g1-m07 g1-m17 g1-m18 g1-m02 g1-m22 g1-m15 g1-m04 g1-m03 g1-m05 g1-m11 g1-m12 g1-server".split()
def call(origin, verb, argument):
    run = subprocess.run(["repo", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(argument), capture_output=True, text=True, timeout=80)
    return json.loads(run.stdout.strip().splitlines()[0])["result"]["rows"]
def listing(origin, folders):
    try: return {row["dir"]: {name: (kind, size) for name, kind, size, _ in row.get("entries", [])} for row in call(origin, "listing", {"dirs": folders})}
    except Exception: return {}
def tree(origin, folder):
    found, todo = [], [folder]
    while todo:
        for base, entries in listing(origin, todo[:100]).items():
            for name, (kind, _) in entries.items(): (more if str(kind).startswith("d") else found).append(f"{base}/{name}") if (more := globals().setdefault("MORE", [])) is not None else None
        todo = todo[100:] + MORE; MORE.clear()
    return found
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    seen = dict(zip(ORIGINS, pool.map(lambda origin: listing(origin, sorted({os.path.dirname(path) for path in wanted})), ORIGINS)))
for path in wanted:
    folder, name = os.path.split(path); holders = [origin for origin in ORIGINS if name in seen[origin].get(folder, {})]
    print(path[-90:], "<-", holders[:4] or "NOBODY")
    if not holders: continue
    kind, _ = seen[holders[0]][folder][name]; files = tree(holders[0], path) if str(kind).startswith("d") else [path]
    for start in range(0, len(files), 8):
        for row in call(holders[0], "read", {"paths": files[start:start + 8]}):
            if "base64" not in row: print("   unreadable", row.get("path")); continue
            data = base64.b64decode(row["base64"]); assert hashlib.sha256(data).hexdigest() == row["sha256"]
            target = os.path.join(copy, row["path"])
            if os.path.exists(target): continue
            os.makedirs(os.path.dirname(target), exist_ok=True); open(target, "wb").write(data); print("   +", row["path"][-100:])
