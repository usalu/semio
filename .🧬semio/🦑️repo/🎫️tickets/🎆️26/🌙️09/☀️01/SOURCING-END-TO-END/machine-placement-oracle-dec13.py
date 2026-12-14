import json, ntpath, pathlib, posixpath

def place(row):
    path = ntpath if row["platform"] == "win32" else posixpath
    root, directory, scope, parts, live = (row[k] for k in ("root", "directory", "scope", "segments", "liveRoot"))
    if scope is not None and (scope != "products" or directory is None or not path.isabs(directory) or path.normpath(directory) != directory or len(directory) > 120):
        return None
    if (parts[:3] in ([".cache", "b", "l"], [".cache", "b", "c"]) or scope == "products" and parts[0] in (".cache", ".nx")) and live and path.isabs(live) and path.normpath(live) == live:
        root = live
    default = path.join(root, *parts)
    if not directory or not path.isabs(directory) or len(directory) > 120:
        return default
    base, own = path.normcase(path.normpath(directory)), path.normcase(path.normpath(root))
    if own == base or base == path.normcase(path.join(own, ".cache")) or own.startswith(base.rstrip(path.sep) + path.sep):
        return default
    if scope == "products":
        return path.join(directory, *parts[1:]) if parts[:3] == [".cache", "b", "p"] else default
    if parts[0] == ".cache": return path.join(directory, *parts[1:])
    if parts[0] == ".nx": return path.join(directory, "nx", *parts[1:])
    return default

rows = json.loads(pathlib.Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🧫️fixtures/products-scope.json").read_text())["cases"]
for row in rows:
    got = place(row)
    assert got == row["expected"], (row["name"], got, row["expected"])
print(f"Independent pathlib oracle: {len(rows)} placement cases passed")
