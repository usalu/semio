"""🩹 Finds path dependencies and mounted modules that do not exist here, asks the machine that last published the referring file for them, and places its exact bytes. Never overwrites. Repeats until nothing changes. First refreshes every file it placed earlier whose owner has changed it since, unless it was edited here. With --crates=<manifest list> it checks sources only below those crates and manifests everywhere. Usage: heal-missing-sources.py [--apply] [--quiet-minutes=N] [--crates=<file>] [--here=<this machine's origin>]"""
import base64, glob, hashlib, json, os, re, subprocess, sys, time

apply = "--apply" in sys.argv
quiet = next((int(a.split("=")[1]) for a in sys.argv if a.startswith("--quiet-minutes=")), 10) * 60
crates = next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--crates=")), None)
scope = None if crates is None else tuple({os.path.relpath(line.strip()).split("/📦️packages/")[0] + "/" for line in open(crates) if line.strip()})
ROOTS = ["🧰️framework", "✏️s", "🌎️hub"]
SKIP = {"target", "node_modules", "dist", ".git", ".cache", "🗑️generated", "🤖️generated"}
PATH_DEP = re.compile(r'^[^#\n]*\bpath\s*=\s*"([^"]+)"', re.M)
MOUNT = re.compile(r'^\s*((?:#\[[^\n]*\]\s*\n\s*)*)#\[path\s*=\s*"([^"]+)"\]\s*\n((?:\s*#\[[^\n]*\]\s*\n)*)\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;', re.M)
IMPORT = re.compile(r'''(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"']+\.(?:tsx?|json))["']''')

INLINE = re.compile(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:#\[[^\n]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?\bmod\s+(\w+)\s*\{')

def enclosing(text, position):
    """🪆️ The folder that the inline modules open around a position add to a mount, as Rust resolves it."""
    folder, modules = "", [(m.end(), m.group(1) or m.group(2)) for m in INLINE.finditer(text, 0, position)]
    for start, name in modules:
        depth = 1
        for brace in re.finditer(r"[{}]", text[start:position]):
            depth += 1 if brace.group() == "{" else -1
            if depth == 0:
                break
        if depth:
            folder = os.path.join(folder, name)
    return folder

def missing():
    found = {}
    for root in ROOTS:
        for folder, folders, files in os.walk(root):
            folders[:] = [f for f in folders if f not in SKIP]
            for name in files:
                path = os.path.join(folder, name)
                if name == "Cargo.toml":
                    text = open(path, encoding="utf8", errors="ignore").read()
                    for target in PATH_DEP.findall(text):
                        full = os.path.normpath(os.path.join(folder, target))
                        if not target.endswith(".rs"):
                            full = os.path.join(full, "Cargo.toml")
                        if not os.path.exists(full):
                            found.setdefault(full, path)
                elif scope is not None and not name.endswith(".ts") and not path.startswith(scope):
                    continue
                elif name == "🦀️.rs":
                    text = open(path, encoding="utf8", errors="ignore").read()
                    for mount in MOUNT.finditer(text):
                        full = os.path.normpath(os.path.join(folder, enclosing(text, mount.start()), mount.group(2)))
                        if not os.path.exists(full) and not os.path.exists(os.path.join(folder, mount.group(2))):
                            found.setdefault(full, path)
                elif name in ("🟦️.ts", "🟦️.tsx"):
                    text = open(path, encoding="utf8", errors="ignore").read()
                    for target in IMPORT.findall(text):
                        full = os.path.normpath(os.path.join(folder, target))
                        if not os.path.exists(full) and not any(part in SKIP for part in full.split("/")):
                            found.setdefault(full, path)
    return {path: by for path, by in found.items() if "/🧪️tests/" not in path or path.endswith("Cargo.toml") or scope is not None and path.startswith(scope)}

CACHE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🗑️generated", "journal-cache.json")

def journal(paths):
    state = json.load(open(CACHE)) if os.path.exists(CACHE) else {"offsets": {}, "last": {}, "deleted": {}}
    offsets, last, deleted = state["offsets"], state["last"], state["deleted"]
    for segment in glob.glob("/Volumes/semio-store/v1/origins/*/segments/*.jsonl"):
        origin, start = segment.split("/origins/")[1].split("/")[0], offsets.get(segment, 0)
        if os.path.getsize(segment) <= start:
            continue
        with open(segment, "rb") as stream:
            stream.seek(start)
            data = stream.read()
        end = data.rfind(b"\n") + 1
        offsets[segment] = start + end
        for raw in data[:end].split(b"\n"):
            line = raw.decode("utf8", "ignore")
            path, clock, kind = (re.search(pattern, line) for pattern in (r'"path":"((?:[^"\\\\]|\\\\.)*)"', r'"hlc":"([^"]*)"', r'"operation":"([^"]*)"'))
            if not (path and clock and kind):
                continue
            rows = last.setdefault(path.group(1), {})
            rows[origin] = max(rows.get(origin, ""), clock.group(1))
            if kind.group(1) == "delete":
                deleted[path.group(1)] = max(tuple(deleted.get(path.group(1), ("", ""))), (clock.group(1), origin))
    os.makedirs(os.path.dirname(CACHE), exist_ok=True)
    with open(CACHE + f".{os.getpid()}.new", "w") as out:
        json.dump(state, out, ensure_ascii=False)
    os.replace(CACHE + f".{os.getpid()}.new", CACHE)
    return last, deleted

def call(origin, verb, request):
    done = subprocess.run(["repo", "--language=en", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True)
    for line in done.stdout.split("\n"):
        if line.startswith('{"ok"'):
            answer = json.loads(line)
            return answer["result"] if answer["ok"] else None
    return None

def folder_files(origin, folders):
    queue, files = {folder: folder for folder in folders}, {folder: [] for folder in folders}
    while queue:
        batch = list(queue)[:200]
        result = call(origin, "listing", {"dirs": batch})
        owners = {folder: queue.pop(folder) for folder in batch}
        if result is None:
            return files
        for folder in result.get("rest", []):
            queue[folder] = owners[folder]
        for row in result["rows"]:
            for name, kind, size, changed in row.get("entries") or []:
                path = f"{row['dir']}/{name}"
                if name in SKIP or name == "Cargo.lock" and "/📦️packages/" in path:
                    continue
                if kind == "d":
                    queue[path] = owners[row["dir"]]
                elif kind == "f":
                    files[owners[row["dir"]]].append((path, changed / 1000))
    return files

def place(origin, paths):
    placed = 0
    while paths:
        result = call(origin, "read", {"paths": paths[:16]})
        if result is None:
            return placed
        paths = paths[16:] + result.get("rest", [])
        for row in result["rows"]:
            if not isinstance(row.get("base64"), str):
                continue
            data = base64.b64decode(row["base64"])
            if row.get("sha256") and hashlib.sha256(data).hexdigest() != row["sha256"]:
                continue
            os.makedirs(os.path.dirname(row["path"]), exist_ok=True)
            try:
                with open(row["path"], "xb") as out:
                    out.write(data)
                placed += 1
                ledger[row["path"]] = [origin, hashlib.sha256(data).hexdigest()]
                print("PLACED", origin, row["path"])
            except FileExistsError:
                pass
    return placed

HERE = next((a.split("=")[1] for a in sys.argv if a.startswith("--here=")), "g1-m21")
NOBODY = os.path.join(os.path.dirname(CACHE), "nobody-has.json")
LEDGER = os.path.join(os.path.dirname(CACHE), "placed-files.json")
ledger = json.load(open(LEDGER)) if os.path.exists(LEDGER) else {}

def remember():
    with open(LEDGER, "w") as out:
        json.dump(ledger, out, ensure_ascii=False, indent=1)

def digest(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()

def refresh():
    by_origin, published = {}, journal(set())[0]
    for path, (origin, sha) in list(ledger.items()):
        if os.path.exists(path) and digest(path) == sha and not set(published.get(path, {})) - {HERE}:
            by_origin.setdefault(origin, []).append(path)
        else:
            del ledger[path]
    for origin, paths in by_origin.items():
        rows = []
        while paths:
            result = call(origin, "read", {"paths": paths[:16]})
            if result is None:
                break
            paths = paths[16:] + result.get("rest", [])
            rows += result["rows"]
        for row in rows:
            if not isinstance(row.get("base64"), str):
                continue
            data = base64.b64decode(row["base64"])
            sha = hashlib.sha256(data).hexdigest()
            if sha != ledger[row["path"]][1] and digest(row["path"]) == ledger[row["path"]][1]:
                print("REFRESHED" if apply else "OUTDATED", origin, row["path"], flush=True)
                if apply:
                    with open(row["path"], "wb") as out:
                        out.write(data)
                    ledger[row["path"]] = [origin, sha]
    remember()

def home(path):
    folder = os.path.dirname(path)
    return folder.split("/📦️packages/")[0] if os.path.basename(path) == "Cargo.toml" and "/📦️packages/" in folder else folder

refresh()
for turn in range(6):
    found = missing()
    print(f"round {turn + 1}: {len(found)} missing", flush=True)
    last, deleted = journal(set(found) | set(found.values()))
    order = {path: [o for o, _ in sorted(last.get(by, {}).items(), key=lambda item: item[1], reverse=True)][:4] for path, by in found.items()}
    asked_before = json.load(open(NOBODY)) if os.path.exists(NOBODY) else {}
    known = {path: max(last.get(by, {"": ""}).values()) for path, by in found.items()}
    open_paths, placed = {path for path in found if asked_before.get(path) != known[path]}, 0
    for rank in range(4):
        asked = {}
        for path in open_paths:
            if rank < len(order[path]):
                asked.setdefault(order[path][rank], []).append(path)
        for origin, paths in asked.items():
            files = folder_files(origin, {home(path) for path in paths})
            wanted = set()
            for path in paths:
                there = files[home(path)]
                if any(p == path for p, _ in there):
                    open_paths.discard(path)
                    for p, changed in there:
                        if not os.path.exists(p):
                            if time.time() - changed > quiet:
                                wanted.add(p)
                            elif p == path:
                                print("STILL EDITED", origin, p)
                    if not apply:
                        print("AT", origin, path)
            if apply and wanted:
                placed += place(origin, sorted(wanted))
    for path in sorted(open_paths):
        print("NOBODY HAS", path + (f" (deleted by {deleted[path][1]})" if path in deleted else ""), "<-", found[path], order[path])
    with open(NOBODY, "w") as out:
        json.dump({path: known[path] for path in found if path in open_paths or asked_before.get(path) == known[path]}, out, ensure_ascii=False)
    remember()
    if not placed:
        break
