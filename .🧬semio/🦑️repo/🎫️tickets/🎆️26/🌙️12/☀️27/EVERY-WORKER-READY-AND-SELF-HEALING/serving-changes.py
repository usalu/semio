"""Records every change of the serve verdict of the fleet from the serving records, with the time each state began. Reads only the store. Arguments: minutes to watch, JSON lines file."""
import json,os,sys,time
S="/Users/Shared/semio-store/v1/origins/";end=time.time()+60*float(sys.argv[1]);last={}
while time.time()<end:
    for o in sorted(os.listdir(S)):
        try: r=json.load(open(S+o+"/serving.json"));v=r["verdict"];at=r["updatedMs"]/1000
        except Exception: continue
        if time.time()-at>900: continue
        began=at-int(v["detail"]) if v["reason"]=="promoting" and str(v["detail"]).isdigit() else at;key=(v["reason"],v["detail"][:12] if v["reason"]=="previous" else "")
        if last.get(o)!=key:
            last[o]=key;open(sys.argv[2],"a").write(json.dumps({"origin":o,"at":round(at),"began":round(began),"serves":v["serves"],"reason":v["reason"],"detail":v["detail"][:300]},ensure_ascii=True)+"\n")
    time.sleep(4)
