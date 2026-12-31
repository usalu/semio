"""⏱️ Writes the sync rounds of some machines from their published activity: one line per finished round (time, machine, seconds, waiting count), read every 5 s from the hub's own disk; asks no machine. Usage: python3 -I rounds-log.py <minutes> <out.jsonl> <g1-m18> ..."""
import json,sys,time
O="/Users/Shared/semio-store/v1/origins/";end=time.time()+float(sys.argv[1])*60;last={};seen={}
with open(sys.argv[2],"a",encoding="utf8") as f:
    while time.time()<end:
        for m in sys.argv[3:]:
            try:a=json.load(open(O+m+"/activity.json"));t=json.load(open(O+m+"/attest.json"))
            except (OSError,ValueError):continue
            s=a.get("stage");seen.setdefault(m,{}).setdefault(s,0);seen[m][s]+=5;q=t.get("queue") or {}
            if last.get(m)!=a.get("turnMs"):
                last[m]=a.get("turnMs");f.write(json.dumps({"at":time.time(),"machine":m,"seconds":round((a.get("turnMs") or 0)/1000,1),"stages":seen.pop(m,{}),"in":len(q.get("incoming") or []) if isinstance(q.get("incoming"),list) else q.get("incoming"),"done":a.get("done"),"total":a.get("total")})+"\n");f.flush()
        time.sleep(5)
