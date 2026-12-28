import json, os, stat, sys

root, skip = sys.argv[1], {tuple(pair) for pair in json.loads(sys.argv[2])}
rows = []
for directory, names, files in os.walk(root, followlinks=False):
    prefix = "" if directory == root else os.path.relpath(directory, root).replace(os.sep, "/")
    names[:] = [name for name in names if (prefix, name) not in skip]
    for name in names + [name for name in files if (prefix, name) not in skip]:
        found = os.lstat(os.path.join(directory, name))
        kind = "link" if stat.S_ISLNK(found.st_mode) else "directory" if stat.S_ISDIR(found.st_mode) else "file" if stat.S_ISREG(found.st_mode) else "other"
        path = f"{prefix}/{name}" if prefix else name
        rows.append([path, kind] + ([] if kind == "directory" else [found.st_size, found.st_mtime_ns, found.st_ctime_ns, found.st_ino, found.st_mode]))
print(json.dumps(sorted(rows)))
