"""🐍️ Independent oracle for the single-instance lease of the idle cache collector: who keeps it and which command is the idle collector."""
import json,sys
data=json.load(sys.stdin)
def keeps(record,alive):
    if not isinstance(record,dict):return False
    pid,start=record.get("pid"),record.get("startMs")
    if not isinstance(pid,int) or pid<1 or not isinstance(start,int) or start<1:return False
    return alive
print(json.dumps({
    "cases":["refused" if keeps(c["record"],c["alive"]) else "acquired" for c in data["cases"]],
    "invocations":[len(i["args"])>=2 and i["args"][0]=="cache" and i["args"][1]=="gc" and "--idle" in i["args"] for i in data["invocations"]],
}))
