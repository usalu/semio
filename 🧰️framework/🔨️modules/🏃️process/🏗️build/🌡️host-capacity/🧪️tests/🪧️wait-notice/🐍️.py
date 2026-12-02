"""🪧️ Independent model of how a waiting admission reports itself at a progress tick: the whole line when it has none yet or its reason, blockers or wait limit changed, the short line once the heartbeat interval passed since the last written line, nothing otherwise."""
import json,os
f=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🧫️fixtures","🔣️.json"),encoding="utf8"))
def notice(c):
    p,n=c["previous"],c["facts"]
    if p is None:
        return "full"
    if (p["reason"],p["blockers"],p["pastDeadline"])!=(n["reason"],n["blockers"],n["pastDeadline"]):
        return "full"
    return "again" if n["nowMs"]-p["writtenAtMs"]>=f["heartbeatMilliseconds"] else "none"
print(json.dumps({c["name"]:notice(c) for c in f["cases"]},ensure_ascii=False))
