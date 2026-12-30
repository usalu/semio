"""🧾️ Keeps the record of what changes in the frozen compile tree `~/.l/raster/check` after `l2n` was put in it.
`checked.py snapshot` stores every file's digest once; `checked.py changes` lists what differs since; `checked.py candidate`
`checked.py waves` appends to
`l2n-merge-2026-12-27/wave-changes.md` which files l2n touches have changed in live since it was frozen (recorded, not
merged); `checked.py candidate` writes `~/raster-integrated` (base = the tree without l2n, new = its final state) for `freeze.py`, so the live landing carries
l2n and every compile fix in one three-way step."""
import gzip, hashlib, json, os, pathlib, shutil, sys, time
import land

CHECK = pathlib.Path.home() / ".l/raster/check"
SECOND = pathlib.Path.home() / ".l/raster/second"
OUT = pathlib.Path.home() / "raster-integrated"
MERGED_ON_APPLY = ("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml",)
STORE = pathlib.Path.home() / ".l/l2n/check-snapshot.json.gz"
SKIP = {"target", "node_modules", ".git", ".cache", "dist"}


def digest(content):
    return None if content is None else hashlib.sha256(content).hexdigest()


def scan():
    for folder, names, files in os.walk(CHECK):
        names[:] = [name for name in names if name not in SKIP]
        for name in files:
            path = os.path.join(folder, name)
            if not os.path.islink(path) and not name.endswith((".rej", ".orig")):
                yield os.path.relpath(path, CHECK), path


def stamp(path):
    status = os.lstat(path)
    return [status.st_size, status.st_mtime_ns]


def snapshot():
    assert not STORE.exists(), "already taken"
    STORE.parent.mkdir(parents=True, exist_ok=True)
    record = {relative: stamp(path) + [digest(pathlib.Path(path).read_bytes())] for relative, path in scan()}
    with gzip.open(STORE, "wt", encoding="utf-8") as file:
        json.dump(record, file, ensure_ascii=False)
    print(len(record), "files recorded")


def changes():
    with gzip.open(STORE, "rt", encoding="utf-8") as file:
        record = json.load(file)
    seen, found = set(), {}
    for relative, path in scan():
        seen.add(relative)
        known = record.get(relative)
        if known is None or known[:2] != stamp(path) and known[2] != digest(pathlib.Path(path).read_bytes()):
            found[relative] = known and known[2]
    found.update({relative: known[2] for relative, known in record.items() if relative not in seen})
    return found


def earlier(path, wanted, after):
    """The content with digest `wanted`, from the l2n freeze or any tree that still holds it."""
    for content in (after.get(path), land.read(SECOND / path), land.read(land.REPO / path)):
        if digest(content) == wanted:
            return content
    sys.exit(f"the content before the fix of {path} is nowhere to be found")


def without_l2n(path, before, after):
    """⏪️ A file that had moved between the freeze and the clone: what the clone held before l2n, taken from it by reversing
    l2n alone."""
    import tempfile
    with tempfile.TemporaryDirectory() as scratch:
        content, reason = land.merge(path, land.read(CHECK / path), after[path], before[path], pathlib.Path(scratch))
    assert not reason, (path, reason)
    return content


def waves():
    before, after = land.trees("l2n-2026-12-27")
    touched = sorted(set(before) | set(after))
    moved = [path for path in touched if land.read(land.REPO / path) != before.get(path)]
    record = pathlib.Path(__file__).resolve().parent / "l2n-merge-2026-12-27/wave-changes.md"
    with record.open("a", encoding="utf-8") as file:
        if not record.stat().st_size:
            file.write("# Files l2n touches that changed in live after the 17:39 freeze (recorded, not merged)\n")
        file.write(f"\n## {time.strftime('%H:%M')}: {len(moved)} of {len(touched)}\n" + "".join(f"- {path}\n" for path in moved))
    print(f"{len(moved)} of {len(touched)} touched files differ in live")


def candidate():
    before, after = land.trees("l2n-2026-12-27")
    fixed = changes()
    for folder in ("base", "new"):
        shutil.rmtree(OUT / folder, ignore_errors=True)
    files = []
    for path in sorted(set(before) | set(after) | set(fixed)):
        final = land.read(CHECK / path)
        if path in before or path in after:
            base = before.get(path)
        else:
            base = None if fixed[path] is None else earlier(path, fixed[path], after)
        if path in MERGED_ON_APPLY:
            base = without_l2n(path, before, after)
        if base == final:
            continue
        files.append(path)
        for side, content in (("base", base), ("new", final)):
            if content is not None:
                target = OUT / side / path
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(content)
    (OUT / "manifest.json").write_text(json.dumps({"files": files, "from": str(CHECK)}, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"{len(files)} files; {len(fixed)} changed in the check tree since the snapshot")


if __name__ == "__main__":
    command = sys.argv[1]
    if command == "changes":
        for path, known in sorted(changes().items()):
            print("new " if known is None else "gone" if not (CHECK / path).exists() else "fix ", path)
    else:
        {"snapshot": snapshot, "candidate": candidate, "waves": waves}[command]()
