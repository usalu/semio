import json, os, sys
from pathlib import PurePosixPath

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
base = PurePosixPath(sys.argv[2])
names = {"live": base / "live", "snapshot": base / "lane", "other": base / "other", "snapshot-other": base / "lane-other"}


def path(token):
    head, _, rest = token.partition("/")
    if head == ".":
        return base
    return names[head] / rest if rest else names[head]


def under(candidate, root):
    try:
        candidate.relative_to(root)
        return True
    except ValueError:
        return False


out = {"origins": {}, "ownership": {}, "checkout": {}}
for row in fixture["origins"]:
    visible = row["receipt"] == "valid"
    out["origins"][row["id"]] = str(names["live"]) if visible and under(path(row["candidate"]), names["snapshot"]) else None
for row in fixture["ownership"]:
    root, original, workspace = path(row["root"]), path(row["original"]), path(row["workspace"])
    if root != original and under(workspace, root):
        owned = str(original)
    elif under(workspace, original):
        owned = str(workspace)
    else:
        owned = None
    out["ownership"][row["id"]] = owned
for row in fixture["checkout"]:
    held = row["value"]
    root = path(held["workspaceRoot"])
    original = path(held["originalRoot"]) if "originalRoot" in held else root
    out["checkout"][row["id"]] = path(row["path"]) in (root, original)
print(json.dumps(out))
