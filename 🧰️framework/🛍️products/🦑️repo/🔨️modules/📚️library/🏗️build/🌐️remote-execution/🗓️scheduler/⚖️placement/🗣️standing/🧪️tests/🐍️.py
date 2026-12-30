import json,sys

RECOVERY=json.load(open(sys.argv[1],encoding="utf-8"))["policy"]["recovery"]
BOOKED=int(sys.argv[2])

CONTROL=("semio-offload","semio-origin","semio-peak-mb","semio-implementation","semio-need-class")

def required_of(platform,entry):
    own=[p for p in platform if p["name"] not in CONTROL]
    if entry is None:
        return own
    ident=entry["report"]["platform"]
    named={p["name"] for p in own}
    out=list(own)
    for name,value in (("Arch",ident["arch"]),("OSFamily",ident["os"]),("semio-toolchain",ident["toolchain"]),("semio-target",ident["target"])):
        if name.startswith("semio-") and "semio-checkout-test" in named:
            continue
        if value is not None and name not in named:
            out.append({"name":name,"value":value})
    return out

def peak_of(platform):
    for p in platform:
        if p["name"]=="semio-peak-mb" and p["value"].isdigit() and len(p["value"])<=9:
            return int(p["value"])
    return 0

def reason_without_room(w,entry,now,declared,operation):
    peak=declared or BOOKED
    if w["draining"]:
        return "draining"
    if w["running"]>=w["concurrency"]:
        return "slots"
    if now<w["refusedUntilMs"]:
        return "cooling"
    if any(now<c["untilMs"] and peak>=c["peakMegabytes"] for c in w.get("cooldowns",[])):
        return "cooling"
    if entry is None:
        return "open" if declared<=0 else "silent"
    r=entry["report"]
    if r["pressure"]=="critical":
        return "pressure"
    if not r["headroom"]:
        return "headroom"
    if operation and "need" not in r:
        return "generation"
    if r["freeMegabytes"]-w.get("committedMegabytes",0)<peak:
        return "memory"
    return "open"

def takes_while_recovering(platform,offered):
    if any(p["name"]=="semio-operation" and p["value"] in RECOVERY["capabilities"] for p in platform):
        return True
    plain=RECOVERY["plain"]
    declared={p["value"] for p in platform if p["name"]==plain["property"]}&set(plain["values"])
    marked={p["name"] for p in platform}&set(plain["sealed"])
    named=RECOVERY["implementation"]
    wanted={p["value"] for p in platform if p["name"]==named}
    held={p["value"] for p in offered if p["name"]==named} if offered is not None else set()
    return (bool(declared) and not marked) or bool(wanted & held)

def standing(case):
    table,now,op=case["table"],case["now"],case["operation"]
    entry_of=table.get(op["requester"]) if op["requester"] is not None else None
    required=required_of(op["platform"],entry_of)
    pin=next((p["value"] for p in required if p["name"]=="semio-pin"),None)
    rest=[p for p in required if p["name"]!="semio-pin"]
    peak=peak_of(op["platform"])
    states,compatible,headroom,fit=[],0,0,0
    for w in case["workers"]:
        key=w["origin"] or w["name"]
        state=reason_without_room(w,table.get(w["origin"]),now,peak,any(p["name"]=="semio-operation" for p in op["platform"]))
        if state=="open":
            headroom+=1
        offered={(p["name"],p["value"]) for p in w["properties"]}
        missing=next((p["name"] for p in rest if (p["name"],p["value"]) not in offered),None)
        if key in op["tried"]:
            states.append([key,"tried",None])
        elif key==op["requester"]:
            states.append([key,"requester",None])
        elif missing is not None:
            states.append([key,"platform",missing])
        elif (RECOVERY["property"],RECOVERY["value"]) in offered and not takes_while_recovering(op["platform"],w["properties"]):
            states.append([key,"not-serving",None])
        else:
            compatible+=1
            if state=="open":
                fit+=1
            states.append([key,state,None])
    if pin is not None and not any((w["origin"] or w["name"])==pin for w in case["workers"]):
        states.append([pin,"absent",None])
    return {"workers":len(case["workers"]),"compatible":compatible,"headroom":headroom,"fit":fit,"pin":pin,"rows":states}

cases=json.load(sys.stdin)
json.dump([standing(c) for c in cases],sys.stdout)
