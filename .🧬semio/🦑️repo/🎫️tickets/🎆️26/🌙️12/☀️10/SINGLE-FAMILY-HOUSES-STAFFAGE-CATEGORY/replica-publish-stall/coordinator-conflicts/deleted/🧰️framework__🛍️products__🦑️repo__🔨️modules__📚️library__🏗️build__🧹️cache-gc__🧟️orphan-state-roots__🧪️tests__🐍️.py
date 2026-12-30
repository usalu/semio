"""🐍️ Independent oracle for the decision table of one orphan state root: reads the facts of every case and prints the reason of each."""
import json,sys
def decide(f):
    for reason,hit in (("own",f["own"]),("table-unknown",f["tables"]=="unknown"),("referenced",f["referenced"]),("holders-unknown",f["holders"]=="unknown"),("held",f["holders"]=="held"),("young",f["young"])):
        if hit:return reason
    return "stale"
print(json.dumps([decide(c["facts"]) for c in json.load(sys.stdin)]))
