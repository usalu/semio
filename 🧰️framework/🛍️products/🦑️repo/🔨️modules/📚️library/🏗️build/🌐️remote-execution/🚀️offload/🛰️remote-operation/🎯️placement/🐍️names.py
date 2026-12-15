import json,sys
cases=json.load(sys.stdin)
def resolve(requested,known):
    if requested in known:return requested
    wanted=requested.lower()
    found=[name for name in known if name.lower().endswith("-"+wanted)]
    return found[0] if len(found)==1 else None
print(json.dumps([resolve(case["requested"],case["known"]) for case in cases]))
