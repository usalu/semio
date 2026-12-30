"""⏸️ Puts the last complete version of files live while a batch of another machine is half delivered, and gives the author's version back once the missing file is there.

Every file of the whole tree with the same arrival seconds that differs from the complete version is held with the named ones, and the list is printed: a batch is held whole or not at all.

Usage: python3 hold-version.py <repository root> <root of the complete version> <missing file> <file> …
"""
import os, sys, time

root, complete, missing, files = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
os.chdir(root)


def text(path):
    with open(path, "rb") as source:
        return source.read()


def put(path, content):
    with open(path + ".hold", "wb") as target:
        target.write(content)
    os.replace(path + ".hold", path)


def batch(named):
    """📦️ The named files and every file of the whole tree that arrived within a second of one of them and differs from the complete version."""
    arrived = {int(os.stat(path).st_mtime) for path in named}
    found = list(named)
    for directory, names, entries in os.walk("."):
        names[:] = [name for name in names if name not in ("node_modules", ".git", ".cache", "target", "🗑️generated")]
        for name in entries:
            path = os.path.relpath(os.path.join(directory, name))
            try:
                if path not in found and any(abs(int(os.stat(path).st_mtime) - second) <= 1 for second in arrived) and os.path.exists(os.path.join(complete, path)) and text(path) != text(os.path.join(complete, path)):
                    found.append(path)
            except OSError:
                continue
    return found


authors, held = {}, {}
if not os.path.exists(missing):
    files = batch(files)
    print(time.strftime("%T"), f"batch of {len(files)} file(s):", *files, sep="\n  ", flush=True)
    for path in files:
        authors[path], held[path] = text(path), text(os.path.join(complete, path))
    keep = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🗑️generated", "held", time.strftime("%Y%m%d-%H%M%S"))
    for path in files:
        os.makedirs(os.path.dirname(os.path.join(keep, path)), exist_ok=True)
        with open(os.path.join(keep, path), "wb") as target:
            target.write(authors[path])
    print(time.strftime("%T"), "the author's versions are kept in", keep, flush=True)
    for path in files:
        put(path, held[path])
        print(time.strftime("%T"), "held:", path, flush=True)
while authors and not os.path.exists(missing):
    time.sleep(3)
for path in authors:
    if text(path) == held[path]:
        put(path, authors[path])
        print(time.strftime("%T"), "author's version back:", path, flush=True)
    else:
        print(time.strftime("%T"), "a newer version arrived meanwhile, left as it is:", path, flush=True)
