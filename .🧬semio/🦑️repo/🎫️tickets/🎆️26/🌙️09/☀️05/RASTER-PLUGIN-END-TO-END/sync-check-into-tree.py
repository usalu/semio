"""🔄️ Copies every source file of the frozen copy that differs into a recreated build tree and lists it; `--dry` only lists."""
import filecmp, os, shutil, sys

source, tree = sys.argv[1], sys.argv[2]
dry = "--dry" in sys.argv
skip = {".cache", "node_modules", "target", "🗑️generated", "__pycache__", ".git"}
copied = []
for top in ["🧰️framework", "✏️s", "🌎️hub", ".cargo", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
    start = os.path.join(source, top)
    if os.path.isfile(start):
        files = [start]
    else:
        files = []
        for directory, names, entries in os.walk(start):
            names[:] = [name for name in names if name not in skip]
            files.extend(os.path.join(directory, entry) for entry in entries)
    for path in files:
        if os.path.islink(path):
            continue
        relative = os.path.relpath(path, source)
        target = os.path.join(tree, relative)
        if os.path.isfile(target) and filecmp.cmp(path, target, shallow=False):
            continue
        copied.append(relative)
        if not dry:
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copyfile(path, target)
print("\n".join(sorted(copied)))
print(len(copied), "files", file=sys.stderr)
