import json,sys
with open(sys.argv[1],encoding="utf8") as handle:
    vectors=json.load(handle)
own=vectors["protocol"]
for case in vectors["cases"]:
    lowest=own
    for row in case["origins"].values():
        if row.get("state","active")!="active" or row["ageSeconds"]>vectors["liveSeconds"]:
            continue
        lowest=min(lowest,row["protocol"] if isinstance(row["protocol"],int) and row["protocol"]>=1 else 1)
    assert lowest==case["lowest"],case["name"]
for lift in vectors["lifts"]:
    allowed=lift["state"]=="active" or (isinstance(lift["protocol"],int) and lift["protocol"]>=own)
    assert allowed==lift["allowed"],lift["name"]
print("roster vectors agree")
