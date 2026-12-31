import json,sys
for c in json.load(open(sys.argv[1],encoding="utf-8"))["cases"]:
    running={"task"}
    held={"task"} if c["end"]=="none" and c["forgotten"]!="dropped" else set()
    assert bool(running-held)==c["told"],c["name"]
print("ok")
