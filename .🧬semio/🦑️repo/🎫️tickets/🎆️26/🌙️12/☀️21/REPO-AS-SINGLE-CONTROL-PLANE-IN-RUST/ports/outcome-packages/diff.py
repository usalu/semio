"""🧾️ Writes what changed between the packed base and the copy as one patch: python3 -I diff.py <base.tgz> <copy> <patch file> [path prefix …]"""
import difflib, os, pathlib, sys, tarfile

base, copy, out = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
wanted = tuple(sys.argv[4:])
skipped = {"node_modules", "target", "🗑️generated", "__pycache__"}
before, roots = {}, set()
with tarfile.open(base, "r|gz") as packed:
    for entry in packed:
        if entry.isfile() or entry.islnk():
            roots.add(entry.name.split("/")[0])
            if entry.islnk():
                before[entry.name] = None
            elif not wanted or entry.name.startswith(wanted):
                path = copy / entry.name
                same = path.is_file() and path.stat().st_size == entry.size
                data = packed.extractfile(entry).read()
                before[entry.name] = None if same and path.read_bytes() == data else data
after = set()
for folder, folders, files in os.walk(copy / "🧰️framework/🛍️products/🦑️repo/🔨️modules"):
    folders[:] = [name for name in folders if name not in skipped]
    after |= {os.path.relpath(os.path.join(folder, name), copy) for name in files}
text, names = [], []
for name in sorted({name for name, data in before.items() if data is not None} | {name for name in after if name not in before and (not wanted or name.startswith(wanted))}):
    if not {*name.split("/")}.isdisjoint(skipped):
        continue
    old, path = before.get(name), copy / name
    new = path.read_bytes() if path.is_file() else None
    if b"\0" in (old or b"") + (new or b""):
        if not name.split("/")[-1].startswith("._"):
            print("binary, left out:", name)
        continue
    left, right = ((data or b"").decode("utf8").splitlines(keepends=True) for data in (old, new))
    names.append(name)
    text.append(f"diff --git a/{name} b/{name}\n" + ("new file mode 100644\n" if old is None else "deleted file mode 100644\n" if new is None else ""))
    for line in difflib.unified_diff(left, right, "/dev/null" if old is None else f"a/{name}", "/dev/null" if new is None else f"b/{name}"):
        text.append(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n")
out.write_text("".join(text), encoding="utf8")
print(len(names), "files")
print(*names, sep="\n")
