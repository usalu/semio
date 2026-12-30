"""🔁️ Brings the linking tree `~/.l/raster/second` back to live: every file written in live since the tree was cloned, and every
path of the candidates once landed in the tree, is cloned from live again (or removed where live has none)."""
import datetime, os, pathlib, sys
import land, tree

TREE = pathlib.Path.home() / ".l/raster/second"
paths = set()
for name in sys.argv[1:]:
    before, after = land.trees(name)
    paths |= set(before) | set(after)
since = datetime.datetime(2026, 12, 27, 16, 45).timestamp()
for folder, names, files in os.walk(land.REPO):
    names[:] = [name for name in names if name not in tree.SKIP]
    for name in files:
        file = os.path.join(folder, name)
        if not os.path.islink(file) and os.lstat(file).st_ctime > since:
            paths.add(os.path.relpath(file, land.REPO))
done = 0
for path in paths:
    source, target = land.REPO / path, TREE / path
    if source.is_file():
        target.parent.mkdir(parents=True, exist_ok=True)
        target.unlink(missing_ok=True)
        assert tree.libc.clonefile(os.fsencode(source), os.fsencode(target), 1) == 0, path
        done += 1
    elif target.is_file():
        target.unlink()
        done += 1
print("reset in tree:", done)
