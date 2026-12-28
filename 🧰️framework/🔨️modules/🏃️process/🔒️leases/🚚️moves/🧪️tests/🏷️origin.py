"""🏷️ Independent model of the origin note: from the folder, the answers of the check and the cache policy, which note lies beside the set-aside folder."""
import json,sys
partitions=json.load(open(sys.argv[1],encoding="utf8"))["partitions"]
def note(case):
    states=[row["state"] for row in case["answers"]]
    stays=states[0]=="free" and (states[1]=="free" or bool(case["taken"]))
    if not (stays and case["origin"]) or case["blocked"]:return None
    ids=[name for name,row in partitions.items() if case["from"]==row["directory"]]
    return {"version":1,"step":"mover","cause":"stray-write",**({"partition":ids[0]} if ids else {}),"atMs":5000}
print(json.dumps([note(case) for case in json.load(sys.stdin)]))
