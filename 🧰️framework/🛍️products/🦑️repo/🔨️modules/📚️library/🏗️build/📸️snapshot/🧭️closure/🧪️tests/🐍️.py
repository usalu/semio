import json,sys

fixture=json.load(open(sys.argv[1],encoding="utf-8"))
policy=fixture["policy"]

def member(path):
    parts=path.split("/")
    if any(part in policy["excludedSegments"] for part in parts):
        return False
    if len(parts)==1:
        return True
    if parts[0] in policy["roots"]:
        return True
    return parts[0] in policy["rustRoots"] and (len(parts)==2 or parts[1] not in policy["heavyMembers"])

print(json.dumps([member(case["path"]) for case in fixture["cases"]]))
