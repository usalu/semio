"""⏳️ Independent reading of the record of waiting calls: rules from the schema given as argument, cases from standard input, records as JSON.
@see ./🔣️.json
"""
import json,math,re,sys
R=json.load(open(sys.argv[1],encoding="utf-8"));OWN=set(R["ownNames"])

def call(table,pid):
    if pid not in table:return None
    kids=lambda p:[q for q,r in table.items() if r["ppid"]==p]
    chain=[pid]
    while len(chain)<=R["maximumClimb"]:
        up=table[chain[-1]]["ppid"]
        if up<=1 or up not in table or table[up]["name"] not in OWN:break
        if sum(table[k]["name"] in OWN for k in kids(up))>1:break
        chain.append(up)
    members,todo={chain[-1]},[chain[-1]]
    while todo:
        for k in kids(todo.pop()):
            if k not in members:members.add(k);todo.append(k)
    up=table[chain[-1]]["ppid"]
    over,p=set(),up
    while p>1 and p in table and p not in over:over.add(p);p=table[p]["ppid"]
    return members,up>1 and up in table,over

def build(case):
    table=None if not case["rows"] else {r["pid"]:r for r in case["rows"]};mb=lambda s:math.ceil(sum(table[p]["kilobytes"] for p in s)/1024)
    every,rows=set(),[]
    for w in sorted(case["waiters"],key=lambda w:(w["arrivedAtMs"],w["request"]["id"])):
        q=w["request"];held=call(table,w["pid"]) if table else None;row={"operation":q["operation"][:64]}
        if held:every|=held[0]
        if "label" in q and re.fullmatch(r"[A-Za-z0-9_:.\-]{1,48}",q["label"]):row["label"]=q["label"]
        row.update(priority=q["priority"][:32],wantedMegabytes=math.ceil(q["fixedMegabytes"]+q["perJobMegabytes"]*q["preferredJobs"]),leastMegabytes=math.ceil(q.get("minimumMegabytes",q["fixedMegabytes"]+q["perJobMegabytes"]*q["minimumJobs"])),waitingSeconds=max(0,round((case["nowMs"]-w["arrivedAtMs"])/1000)),reason={d["id"]:d["reason"] for d in case["evaluation"]["decisions"]}.get(q["id"],R["unknown"]),programs=len(held[0]) if held else None,heldMegabytes=mb(held[0]) if held else None,grantMegabytes=round(sum(g["reservedMegabytes"] for g in case["grants"] if g["pid"] in held[0]|held[2])) if held else None,callerAlive=held[1] if held else None)
        rows.append(row)
    return {"version":1,"origin":case["origin"],"atMs":case["nowMs"],"count":len(rows),"wantedMegabytes":sum(r["wantedMegabytes"] for r in rows),"grantableMegabytes":max(0,math.floor(case["evaluation"]["headroomMegabytes"])),"measure":case["measure"] if table else None,"programs":len(every) if table else None,"heldMegabytes":mb(every) if table else None,"callerGone":sum(r["callerAlive"] is False for r in rows) if table else None,"longest":rows[:R["maximumRows"]]}

print(json.dumps([build(c) for c in json.load(sys.stdin)]))
