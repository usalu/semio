import json,sys
"""Independent recomputation of the limits arithmetic: line count, status at the warning share and basis points. Reads cases from argv[1], prints one JSON array."""
def lines(data):
    return data.count(b"\n")+(1 if data and not data.endswith(b"\n") else 0)
def status(value,limit,warn):
    return "over" if value>limit else ("near" if value*10000>=limit*warn else "ok")
out=[]
for case in json.load(open(sys.argv[1])):
    if case["kind"]=="lines":
        out.append(lines(case["text"].encode("utf8")))
    else:
        out.append({"status":status(case["value"],case["limit"],case["warn"]),"bp":int(case["value"]*10000/case["limit"]+0.5)})
print(json.dumps(out))
