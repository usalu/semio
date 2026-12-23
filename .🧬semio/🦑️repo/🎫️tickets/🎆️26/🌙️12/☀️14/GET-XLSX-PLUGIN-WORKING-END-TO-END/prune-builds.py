"""🧹️ Removes superseded outputs of one of our own build folders under .cache/b/tmp: a crate output that has a newer sibling and is older than the given number of minutes. Usage: python -I prune-builds.py <folder name> <older than minutes>"""
import collections, os, re, shutil, sys, time

name, minutes = sys.argv[1], int(sys.argv[2])
assert re.fullmatch(r"xlsx-[a-z-]+", name)
root = f"/Users/ueli/Documents/semio/.cache/b/tmp/{name}/build"
limit, groups, gone = time.time() - minutes * 60, collections.defaultdict(list), {}
for base, folders, files in os.walk(root):
    match = re.fullmatch(r"(.+/build/[^/]+)/([0-9a-f]{16})/out", base)
    if not match:
        continue
    folders.clear()
    for file in files:
        found = re.fullmatch(r"(.+)-" + match[2] + r"(\.rlib|\.wasm)?", file)
        if found:
            path = os.path.join(base, file)
            groups[(match[1], found[1], found[2])].append((os.path.getmtime(path), os.path.getsize(path), match[2]))
for (crate, _, _), versions in groups.items():
    versions.sort()
    if len(versions) > 1 and versions[-1][0] >= limit:
        gone.update({f"{crate}/{key}": size for at, size, key in versions[:-1] if at < limit})
for path in gone:
    shutil.rmtree(path)
print(f"{len(gone)} superseded outputs removed, {sum(gone.values()) // 2**20} MB of main outputs")
