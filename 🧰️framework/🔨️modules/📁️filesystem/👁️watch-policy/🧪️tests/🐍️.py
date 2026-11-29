#!/usr/bin/env python3
"""🐍️ Independent oracle of the watch and replication policy. It shares no code with `../🟦️.ts`: it reads the policy value of the schema and the language-agnostic fixture and recomputes the path classes, the backlog report, the tool-output findings and the churn gate with the standard library only.
usage: 🐍️.py     exit 0 when every vector agrees, 1 on any mismatch.
Python 3.9 compatible."""
import json,os,sys,unicodedata
HERE=os.path.dirname(os.path.abspath(__file__))
POLICY=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
def plain(text): return unicodedata.normalize("NFC",text).replace("️","")
ROOT=plain(POLICY["ticketRoot"]).split("/")
def ticket_scope(parts):
    if len(parts)<=len(ROOT) or parts[:len(ROOT)]!=ROOT: return None
    rest=parts[len(ROOT):]
    scripts=plain(POLICY["ticketScripts"])
    if scripts not in rest: return "input"
    at=rest.index(scripts)
    return "proof" if len(rest)>at+3 and rest[at+2].startswith(POLICY["ticketProofPrefix"]) else "script"
def classify(path):
    text=plain(path);parts=text.split("/");scope=ticket_scope(parts)
    for item in POLICY["classes"]:
        if "ticket" in item:
            if item["ticket"]==scope: return item["id"]
            continue
        if any(text==plain(r) or text.startswith(plain(r)+"/") for r in item.get("rooted",[])): return item["id"]
        if any(plain(n) in parts for n in item.get("names",[])): return item["id"]
    return "source"
def backlog(case):
    bound=POLICY["backlog"]["maximumBehindEvents"]
    counts={}
    for path in case["tail"]: counts[classify(path)]=counts.get(classify(path),0)+1
    over=sorted([r for r in case["behind"] if r["events"]>bound],key=lambda r:(-r["events"],r["origin"]))
    top=sorted(counts.items(),key=lambda kv:(-kv[1],kv[0]))[:POLICY["backlog"]["topSources"]]
    total=len(case["tail"])
    return ([{"origin":r["origin"],"events":r["events"],"bound":bound} for r in over],[{"source":s,"events":n,"share":int(100*n/total+0.5)} for s,n in top])
def tool_output(case):
    cfg=POLICY["toolOutput"];found=[]
    for row in case["rows"]:
        name=row["path"].rsplit("/",1)[-1]
        ext=name.rsplit(".",1)[1].lower() if "." in name[1:] else None
        if ext in cfg["extensions"] and classify(row["path"])=="ticket-input" and (row["bytes"]>=cfg["minimumBytes"] or row["rewrites"]>=cfg["minimumRewrites"]): found.append(row)
    found.sort(key=lambda r:(-r["bytes"]*r["rewrites"],r["path"]))
    return [r["path"] for r in found[:cfg["listed"]]]
def churn(case):
    cfg=POLICY["coalesce"];answers=[];state={}
    def free_of(size): return max(cfg["minimumFreeChanges"],min(cfg["freeChanges"],cfg["windowByteBudget"]//max(size,1)))
    for step in case["steps"]:
        path,now,stamp,size=step["path"],step["at"],step["stamp"],step.get("bytes",0)
        if classify(path) in cfg["exemptClasses"]: answers.append("publish");continue
        if path not in state:
            state[path]={"window":now,"count":1,"last":now,"stamp":stamp,"holds":0,"held":None,"shipAt":now,"shipped":size,"until":None};answers.append("publish");continue
        s=state[path];idle=now-s["last"];new=stamp!=s["stamp"];free=free_of(size)
        if new: s["stamp"]=stamp;s["last"]=now
        def ship():
            if now-s["shipAt"]>=cfg["byteWindowMilliseconds"]: s["shipAt"]=now;s["shipped"]=0
            if s["shipped"]>0 and s["shipped"]+size>cfg["byteWindowBudget"]: s["until"]=s["shipAt"]+cfg["byteWindowMilliseconds"];return "hold"
            s["shipped"]+=size;return "publish"
        if s["until"] is not None:
            if now<s["until"]: answers.append("hold");continue
            s.update(window=now,count=1,until=None,held=None,shipAt=now,shipped=0);answers.append(ship());continue
        if s["held"] is not None:
            span=min(cfg["firstHoldMilliseconds"]*(2**(s["holds"]-1)),cfg["maximumHoldMilliseconds"])
            calm=(not new) and idle>=cfg["quietMilliseconds"]
            if calm or now-s["held"]>=span:
                if calm: s["holds"]=0
                s["window"]=now;s["count"]=1 if calm else free;s["held"]=None;answers.append(ship())
            else: answers.append("hold")
            continue
        if now-s["window"]>=cfg["windowMilliseconds"]:
            s["count"]=free if s["holds"]>0 and idle<cfg["windowMilliseconds"] else 0;s["window"]=now
            if idle>=cfg["windowMilliseconds"]: s["holds"]=0
        if not new: answers.append("publish");continue
        s["count"]+=1
        if s["count"]<=free: answers.append(ship())
        else: s["held"]=now;s["holds"]+=1;answers.append("hold")
    return answers
def main():
    bad=[]
    for row in FIXTURE["classes"]:
        got=classify(row["path"])
        if got!=row["class"]: bad.append("class %r: fixture %s, oracle %s"%(row["path"],row["class"],got))
    for case in FIXTURE["backlog"]:
        over,top=backlog(case)
        if over!=case["over"] or top!=case["top"]: bad.append("backlog %s: oracle %s %s"%(case["name"],over,top))
    answers=churn(FIXTURE["churn"])
    if answers!=[s["expect"] for s in FIXTURE["churn"]["steps"]]: bad.append("churn answers %s"%answers)
    for case in FIXTURE["toolOutput"]:
        got=tool_output(case)
        if got!=case["listed"]: bad.append("toolOutput %s: oracle %s"%(case["name"],got))
    for line in bad: print(line)
    print("%d class rows, %d backlog cases, %d churn steps, %d tool-output cases: %s"%(len(FIXTURE["classes"]),len(FIXTURE["backlog"]),len(FIXTURE["churn"]["steps"]),len(FIXTURE["toolOutput"]),"MISMATCH" if bad else "agree"))
    return 1 if bad else 0
if __name__=="__main__": sys.exit(main())
