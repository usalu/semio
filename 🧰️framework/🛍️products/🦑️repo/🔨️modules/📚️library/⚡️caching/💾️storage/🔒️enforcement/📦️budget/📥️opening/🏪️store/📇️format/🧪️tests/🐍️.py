import json, re, sys


def plan(row, protocol):
    marker, fresh = row["marker"], protocol["freshFiles"] + protocol["freshDirectories"] + protocol["freshServices"]
    if marker is not None:
        expected = {"version": 1, "partition": protocol["partition"], "format": protocol["format"], "snapshotVersion": protocol["snapshotVersion"], "recordEncoding": protocol["recordEncoding"]}
        valid = isinstance(marker, dict) and set(marker) == set(expected) | {"backing"} and all(marker[key] == value for key, value in expected.items()) and isinstance(marker["backing"], str) and len(marker["backing"]) <= 96 and re.fullmatch(r"[0-9]+:[0-9]+", marker["backing"]) is not None
        if not valid or marker["backing"].split(":")[0] != row["identityBacking"].split(":")[1]:
            return {"initialize": False, "discard": True}
        return {"initialize": False, "discard": False}
    names = row["names"]
    unclean = row["allocationCount"] != 0 or len(names) > protocol["maximumEntries"] or len(set(names)) != len(names) or any(name not in fresh for name in names)
    return {"initialize": False, "discard": True} if unclean else {"initialize": True, "discard": False}


request = json.load(sys.stdin)
print(json.dumps([plan(row, request["protocol"]) for row in request["rows"]]))
