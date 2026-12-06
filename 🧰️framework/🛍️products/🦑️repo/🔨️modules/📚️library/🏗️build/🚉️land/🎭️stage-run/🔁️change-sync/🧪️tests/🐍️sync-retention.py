import json,sys

def keep(held,mode,staged):
    if held is None or mode!="journal":
        return None
    seen=[]
    for path in held["staged"]+staged:
        if path not in seen:
            seen.append(path)
    return {**held,"staged":seen}

with open(sys.argv[1],encoding="utf-8") as handle:
    cases=json.load(handle)["cases"]
print(json.dumps([{**case,"keep":keep(case["held"],case["mode"],case["staged"])} for case in cases]))
