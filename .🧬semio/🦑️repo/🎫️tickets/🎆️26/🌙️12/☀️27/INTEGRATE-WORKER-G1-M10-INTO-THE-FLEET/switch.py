"""🎚️ Moves the local work of a paused replica over the catch-up without loss. The phases read and write only the paths of a classify.ts result.
`expose <rows> <keep> <merged>`: saves every differing local file to <keep>/local, checks its hash, then sets each clash to the journal head so the catch-up finds nothing to replace.
`restore <rows> <keep> <merged> [--write]`: compares every path with what it has to be after the catch-up and writes the local or merged content on top of the head that has arrived; a head that moved on is merged again. Without --write it only reports."""
import collections, hashlib, json, os, shutil, subprocess, sys, tempfile
phase, rows, keep, merged = sys.argv[1:5]
write = "--write" in sys.argv
root, blobs = os.getcwd(), "/Volumes/semio-store/v1/blobs"
rows = [json.loads(line) for line in open(rows)]
sha = lambda data: hashlib.sha256(data).hexdigest()
def read(path):
    try:
        with open(path, "rb") as data: return data.read()
    except (FileNotFoundError, NotADirectoryError): return None
def blob(digest):
    data = read(f"{blobs}/{digest[:2]}/{digest}")
    if data is None or sha(data) != digest: raise SystemExit(f"blob {digest} is not readable")
    return data
def put(path, data, mode=None):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    handle, temporary = tempfile.mkstemp(prefix=".tmp-switch-", dir=os.path.dirname(path))
    with os.fdopen(handle, "wb") as out: out.write(data)
    os.chmod(temporary, mode if mode is not None else os.stat(path).st_mode & 0o777 if os.path.exists(path) else 0o644)
    os.replace(temporary, path)
def merge(local, base, head):
    with tempfile.TemporaryDirectory() as folder:
        names = [os.path.join(folder, name) for name in ("local", "base", "head")]
        for name, data in zip(names, (local, base, head)): put(name, data)
        run = subprocess.run(["git", "merge-file", "-p", "--diff3", *names], capture_output=True)
        return run.returncode == 0, run.stdout
own = [row for row in rows if not row["class"].startswith("incoming")]
count, notes = collections.Counter(), []
if phase == "expose":
    heads = {row["head"]: blob(row["head"]) for row in own if row["class"].startswith("clash") and row["head"]}
    for row in own:
        live, copy = os.path.join(root, row["path"]), os.path.join(keep, "local", row["path"])
        data = read(live)
        if (data is None) != (row["local"] is None) or data is not None and sha(data) != row["local"]: raise SystemExit(f"changed since the classification: {row['path']}")
        if data is None: continue
        os.makedirs(os.path.dirname(copy), exist_ok=True); shutil.copy2(live, copy)
        if sha(read(copy)) != row["local"]: raise SystemExit(f"copy differs: {copy}")
        count["saved"] += 1
    for row in own:
        if not row["class"].startswith("clash"): continue
        live = os.path.join(root, row["path"])
        if row["head"]: put(live, heads[row["head"]]); count["set to head"] += 1
        else: os.unlink(live); count["removed as at head"] += 1
elif phase == "restore":
    for row in own:
        path, live = row["path"], os.path.join(root, row["path"])
        now, local = read(live), read(os.path.join(keep, "local", path))
        clash = row["class"].startswith("clash")
        wanted = read(os.path.join(merged, path)) if clash else local
        before = row["head"]
        if clash and wanted is None:
            if row["head"] is None: count["deleted by a peer"] += 1; continue
            notes.append(("no merge", path)); count["no merge"] += 1; continue
        if now == wanted: count["already right"] += 1; continue
        current = None if now is None else sha(now)
        if row["class"] == "local-delete":
            if current == before:
                count["delete again"] += 1
                if write: os.unlink(live)
            else: count["peer changed a deleted file"] += 1; notes.append(("peer changed a deleted file", path))
            continue
        if now is None or current == before: result, kind = wanted, "written back"
        else:
            clean, result = merge(wanted, blob(before) if before else b"", now)
            kind = "merged with a newer head" if clean else "conflict"
        count[kind] += 1
        if kind == "conflict":
            for name, data in (("wanted", wanted), ("now", now), ("base", blob(before) if before else b""), ("diff3", result)): put(os.path.join(keep, "conflict", name, path), data)
        if kind != "written back": notes.append((kind, path))
        if write and kind != "conflict" and result != now:
            source = os.path.join(keep, "local", path)
            put(live, result, os.stat(source).st_mode & 0o777 if os.path.exists(source) else None)
print(phase, "write" if write else "", dict(count))
for note in notes: print(*note)
