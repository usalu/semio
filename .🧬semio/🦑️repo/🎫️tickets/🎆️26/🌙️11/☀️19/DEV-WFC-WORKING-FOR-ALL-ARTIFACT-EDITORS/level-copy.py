"""⚖️ Brings the packages the wfc plugin is built from to the state of another machine, inside a frozen copy only.
Files that are absent or differ in size are taken: dates do not tell which side is newer, because a replica writes them on arrival. Files listed in `keep` (our own fixes) are never touched, only named.
Usage: level-copy.py <copy> <origin> <take|show> <keep file>"""
import base64, concurrent.futures, hashlib, json, os, re, subprocess, sys, time
copy, origin, verb, keep = sys.argv[1:5]; keep = {line.strip() for line in open(keep) if line.strip()}; os.chdir(copy)
def call(action, argument):
    for attempt in range(3):
        try:
            run = subprocess.run(["repo", "fleet", "mesh", "call", origin, action, "--input=-", "--json"], input=json.dumps(argument), capture_output=True, text=True, timeout=110, cwd="/Users/ueli/Documents/semio")
            return json.loads(run.stdout.strip().splitlines()[0])["result"]["rows"]
        except Exception as error: last = error
    raise last
packages, todo = set(), []
for base, folders, files in os.walk("✏️s/🔌️plugins/🀄️wfc"):
    folders[:] = [f for f in folders if f not in ("node_modules", "target", ".cache")]
    if "Cargo.toml" in files: todo.append(base)
while todo:
    package = os.path.normpath(todo.pop())
    if package in packages or not os.path.exists(package + "/Cargo.toml"): continue
    packages.add(package)
    todo += [os.path.join(package, path) for path in re.findall(r'\bpath\s*=\s*"([^"]+)"', open(package + "/Cargo.toml", errors="replace").read()) if not path.endswith(".rs")]
roots = {re.split(r"/📦️?packages/", package)[0] for package in packages}
wide = {root for root in roots if "/" not in root}; roots = (roots - wide) | {root + "/📦️packages" for root in wide}
roots = {root for root in roots if "🀄️wfc" not in root and not any(root != other and root.startswith(other + "/") for other in roots)}
print(len(packages), "packages,", len(roots), "folders, narrowed:", wide)
folders = sorted({base for root in roots for base, names, _ in os.walk(root) if not any(part in base for part in ("node_modules", "/target", "/.cache"))}); print(len(folders), "directories", flush=True)
changed, absent, seen = [], [], set()
def look(batch): return call("listing", {"dirs": batch})
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    level = folders
    while level:
        fresh = []
        for rows in pool.map(look, [level[i:i + 200] for i in range(0, len(level), 200)]):
            for row in rows:
                for name, kind, size, stamp in row.get("entries", []):
                    path = f"{row['dir']}/{name}"
                    if str(kind).startswith("d"):
                        if not os.path.isdir(path) and name not in ("node_modules", "target", ".cache"): fresh.append(path)
                    elif not os.path.exists(path): absent.append(path)
                    else:
                        here = os.stat(path); there = stamp / 1000 if stamp > 1e11 else stamp
                        if here.st_size != size: changed.append((path, there - here.st_mtime))
        level = fresh; print("next level", len(level), flush=True)
wanted = [p for p in absent + [p for p, _ in changed] if not p.endswith("Cargo.lock")]
older = [p for p, newer in changed if newer <= 0]; later = {p for p, _ in changed}
print("absent here", len(absent), "different size", len(changed), flush=True); taken = kept = same = 0
batches = [wanted[start:start + 24] for start in range(0, len(wanted), 24)]
with concurrent.futures.ThreadPoolExecutor(5) as pool: results = [row for rows in pool.map(lambda batch: call("read", {"paths": batch}), batches) for row in rows]
for row in results:
    if row:
        if "base64" not in row: continue
        data = base64.b64decode(row["base64"]); path = row["path"]
        if hashlib.sha256(data).hexdigest() != row["sha256"]: print("bad digest", path); continue
        if os.path.exists(path) and open(path, "rb").read() == data: same += 1; continue
        if path in keep: kept += 1; print("KEPT OURS", path[-150:]); continue
        taken += 1
        if verb == "take": os.makedirs(os.path.dirname(path), exist_ok=True); open(path, "wb").write(data)
        (print("+", path[-140:]) if path in later else None)
print("taken", taken, "same content", same, "kept ours", kept)
