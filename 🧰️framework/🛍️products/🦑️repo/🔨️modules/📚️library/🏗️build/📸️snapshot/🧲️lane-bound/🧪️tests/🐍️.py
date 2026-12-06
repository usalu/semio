import json,sys
from pathlib import PurePosixPath

fixture=json.load(open(sys.argv[1]))
live=PurePosixPath(fixture["lane"]["live"]);lane=PurePosixPath(fixture["lane"]["snapshot"])

def bound(row):
    if row["mode"]!="root":
        return row["path"]
    path=PurePosixPath(row["path"])
    if path==lane or lane in path.parents:
        return row["path"]
    if path==live or live in path.parents:
        return str(lane/path.relative_to(live))
    return row["path"]

print(json.dumps([bound(row) for row in fixture["paths"]]))
