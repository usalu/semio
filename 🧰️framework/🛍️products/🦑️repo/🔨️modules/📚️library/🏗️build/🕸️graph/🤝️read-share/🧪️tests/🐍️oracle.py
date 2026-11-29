import json,sys
doc=json.load(open(sys.argv[1],encoding="utf-8"))
out={}
for sc in doc["scenarios"]:
    retain=sc.get("retain",0);clock=0
    flight={};kept={};reads=[];outcomes={};reused=0;abandoned=0;where={}
    def leave(w):
        global abandoned
        key,read=where.pop(w)
        read["waiters"].discard(w)
        if not read["waiters"] and not read["done"] and flight.get(key) is read:
            del flight[key];read["aborted"]=True;abandoned+=1
    for step in sc["steps"]:
        op=step["op"]
        if op=="join":
            w,key=step["w"],step["key"]
            kept={k:v for k,v in kept.items() if v[1]>clock}
            if key in kept:
                reused+=1;outcomes[w]="ok:%s"%kept[key][0];continue
            read=flight.get(key)
            if read is None:
                read={"key":key,"waiters":set(),"done":False,"aborted":False,"keep":step.get("keep",False)};reads.append(read);flight[key]=read
            read["waiters"].add(w);where[w]=(key,read);outcomes[w]="pending"
        elif op=="cancel":
            w=step["w"]
            if outcomes.get(w)=="pending":
                outcomes[w]="cancelled";leave(w)
        elif op=="settle":
            read=reads[step["read"]-1]
            if read["done"] or read["aborted"]:
                read["done"]=True;continue
            read["done"]=True
            if flight.get(read["key"]) is read:del flight[read["key"]]
            for w in list(read["waiters"]):
                outcomes[w]="ok:%s"%step["value"] if step["ok"] else "failed"
                where.pop(w,None)
            read["waiters"].clear()
            if step["ok"] and read["keep"] and retain>0:kept[read["key"]]=(step["value"],clock+retain)
        elif op=="advance":clock+=step["ms"]
    out[sc["id"]]={"reads":len(reads),"reused":reused,"abandoned":abandoned,"aborted":[r["aborted"] for r in reads],"outcomes":outcomes}
print(json.dumps(out,ensure_ascii=False,sort_keys=True))
