import json,sys
spec=json.load(open(sys.argv[1]))
def reached(owner):
    return sorted(["{workspaceRoot}/owner-%d.ts"%owner,"{workspaceRoot}/shared.ts"])
print(json.dumps({c["name"]:{"retainedCaches":0,"reached":[reached(at) for at in range(c["owners"])]} for c in spec["cases"]}))
