"""📊️ What the waiting calls of all Macs hold now, only from `waiters.json` younger than five minutes (older ones are named and left out: on 1 January three stopped Macs had raised my total by 3 GB). Adds one line to waiting-calls-before-and-after.jsonl. usage, from the checkout root: python3 -I waiting-calls-now.py <word for this look>"""
import collections,glob,json,os,sys,time
n=time.time();macs={};old=[];kinds=collections.Counter();held=collections.Counter();small=big=0
for p in sorted(glob.glob("/Users/Shared/semio-store/v1/origins/*/waiters.json")):
    try:d=json.load(open(p))
    except (OSError,ValueError):continue
    if not d.get("count"):continue
    if n-d["atMs"]/1000>300:old.append(f"{d['origin']} {(n-d['atMs']/1000)/60:.0f} min");continue
    macs[d["origin"]]=[d["count"],d.get("heldMegabytes") or 0]
    for w in d.get("longest",[]):
        m=w.get("heldMegabytes") or 0;kinds[w["operation"]]+=1;held[w["operation"]]+=m
        if w["waitingSeconds"]>60:small+=m<60;big+=m>=200
row={"at":time.strftime("%H:%M:%S"),"look":sys.argv[1] if len(sys.argv)>1 else "","calls":sum(c for c,_ in macs.values()),"megabytes":sum(m for _,m in macs.values()),"macs":macs,"listed":{k:[kinds[k],held[k]] for k in kinds},"waiting over a minute":{"under 60 MB":small,"200 MB and more":big},"left out, too old":old}
open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"waiting-calls-before-and-after.jsonl"),"a",encoding="utf8").write(json.dumps(row,ensure_ascii=False)+"\n");print(json.dumps(row,ensure_ascii=False,indent=1))
