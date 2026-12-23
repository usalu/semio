import json, os, stat, sys

request = json.load(sys.stdin)
with open(request["policy"], encoding="utf-8") as handle:
    partitions = json.load(handle)["partitions"].values()
reserved = {row["directory"].split("/")[0].lower() for row in partitions if row.get("placement") == "short-root"}


def survey(root, mounts):
    newest, total, stack = 0.0, 0, [root]
    while stack:
        path = stack.pop()
        if os.path.relpath(path, root).replace(os.sep, "/") in mounts:
            continue
        info = os.lstat(path)
        newest = max(newest, info.st_mtime_ns / 1e6)
        total += info.st_blocks * 512
        if stat.S_ISDIR(info.st_mode):
            stack.extend(os.path.join(path, name) for name in os.listdir(path))
    return {"newestMs": newest, "bytes": total}


print(json.dumps({
    "protected": [name.lower() in reserved for name in request["names"]],
    "surveys": [survey(row["path"], row["mounts"]) for row in request["roots"]],
}))
