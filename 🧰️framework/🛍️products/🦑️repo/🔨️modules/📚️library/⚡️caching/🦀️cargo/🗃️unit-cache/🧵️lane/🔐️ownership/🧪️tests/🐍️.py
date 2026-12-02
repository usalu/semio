import json,re,sys

def verdict(case):
    stamp=case["stamp"]
    found=re.fullmatch(r"([a-z0-9]{1,12}):([1-9][0-9]*):([0-9]+)",stamp) if stamp else None
    if not found: return "unstamped"
    holder=case["holder"]
    if holder is None: return "unclaimed"
    return "owned" if holder["pid"]==int(found.group(2)) and holder["startMs"]==int(found.group(3)) else "foreign"

print(json.dumps([verdict(case) for case in json.load(open(sys.argv[1]))["cases"]]))
