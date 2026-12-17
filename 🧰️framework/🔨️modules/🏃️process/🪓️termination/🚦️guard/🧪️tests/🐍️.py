#!/usr/bin/env python3
"""Independent oracle of the signal guard: decides every fixture case from the schema's limits and prints one plan per case as JSON. Usage: oracle.py <schema.json> <fixture.json>"""
import json,sys
policy=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Policy"]["const"]
fx=json.load(open(sys.argv[2],encoding="utf8"))
me=fx["self"]
def decide(case):
    rows=list(fx["table"])
    if "synthetic" in case:
        s=case["synthetic"];rows+=[{"pid":s["first"]+i,"parent":s["parent"],"group":s["group"],"start":s["start"],"uid":s["uid"]} for i in range(s["count"])]
    targets=list(case["targets"])
    if "targetsRange" in case:
        r=case["targetsRange"];targets+=[{"pid":r["first"]+i,"start":r["start"]} for i in range(r["count"])]
    sig,root=case["signal"],case["root"]
    ok=lambda p:isinstance(p,int) and p>=policy["minimumPid"]
    def no(target,code):return {"sent":[],"refused":[{"target":target,"code":code}]}
    if sig not in policy["signals"]:return no(root["pid"],"signal-unknown")
    row={r["pid"]:r for r in rows}
    ancestry=[me["pid"]]+me["ancestors"]
    shield={row[p]["group"] for p in ancestry if p in row}
    undo=sig=="SIGCONT"
    tree=set()
    if not undo:
        if not ok(root["pid"]):return no(root["pid"],"root-reserved")
        live=row.get(root["pid"])
        if live is None:return no(root["pid"],"root-missing")
        if root["start"]<=0 or live["start"]!=root["start"]:return no(root["pid"],"root-identity")
        if root["pid"] in me["ancestors"]:return no(root["pid"],"root-ancestor")
        if live["uid"]!=me["uid"]:return no(root["pid"],"root-uid")
        todo=[root["pid"]]
        while todo:
            p=todo.pop(0)
            if p in tree or not ok(p):continue
            tree.add(p);todo+=[r["pid"] for r in rows if r["parent"]==p]
    sent,refused,reached=[],[],set()
    for t in targets:
        p=t["pid"]
        if t.get("group"):
            g=0-p
            if not ok(p):refused.append({"target":g,"code":"group-reserved"});continue
            if p in shield:refused.append({"target":g,"code":"group-own"});continue
            inside=[r for r in rows if r["group"]==p]
            if not inside:refused.append({"target":g,"code":"target-missing"});continue
            if any(r["uid"]!=me["uid"] or (not undo and r["pid"] not in tree) or r["pid"] in ancestry for r in inside):refused.append({"target":g,"code":"group-escapes"});continue
            if g not in sent:sent.append(g);reached|={r["pid"] for r in inside}
            continue
        if not ok(p):refused.append({"target":p,"code":"pid-reserved"});continue
        r=row.get(p)
        if r is None:refused.append({"target":p,"code":"target-missing"});continue
        if ("start" not in t and undo) or ("start" in t and r["start"]!=t["start"]):refused.append({"target":p,"code":"identity"});continue
        if r["uid"]!=me["uid"]:refused.append({"target":p,"code":"uid"});continue
        if not undo and p==me["pid"]:refused.append({"target":p,"code":"self"});continue
        if not undo and p in me["ancestors"]:refused.append({"target":p,"code":"ancestor"});continue
        if not undo and p not in tree:refused.append({"target":p,"code":"outside-tree"});continue
        if p not in sent:sent.append(p);reached.add(p)
    if len(reached)>policy["maximumTargets"][sig]:return no(root["pid"],"cap")
    return {"sent":sent,"refused":refused}
print(json.dumps([decide(c) for c in fx["cases"]]))
