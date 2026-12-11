import json,sys
p=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Protocol"]["const"]
def step(i):
    s=i["state"];now=i["nowMs"]
    if s is None:return "start" if i["wantsGrow"] else "none"
    if s["phase"]=="cooldown":return "clear" if not i["wantsGrow"] else ("start" if now-s["sinceMs"]>=p["cooldownSeconds"]*1000 else "cooldown")
    if not i["wantsGrow"]:return "clear"
    if not i["running"]:return "grow"
    return "give-up" if now-s["sinceMs"]>p["drainMaximumSeconds"]*1000 else "wait"
print(json.dumps([step(i) for i in json.load(sys.stdin)]))
