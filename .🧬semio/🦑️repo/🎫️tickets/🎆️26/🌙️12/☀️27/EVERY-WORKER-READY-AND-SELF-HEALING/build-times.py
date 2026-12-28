"""Records every tool build of the fleet from the serving records: begin, end, seconds, result. Reads only the store. Arguments: minutes to watch, JSON lines file."""
import json,os,sys,time
S="/Users/Shared/semio-store/v1/origins/";end=time.time()+60*float(sys.argv[1]);last={}
while time.time()<end:
    for origin in os.listdir(S):
        try: record=json.load(open(S+origin+"/serving.json"))
        except Exception: continue
        verdict,at=record["verdict"],record["updatedMs"]/1000
        if time.time()-at>600: continue
        before=last.get(origin)
        if verdict["reason"]=="promoting": last[origin]=("promoting",at-int(verdict["detail"] or 0),at,True if before and before[0]!="promoting" else bool(before and before[3]))
        else:
            if before and before[0]=="promoting": open(sys.argv[2],"a").write(json.dumps({"origin":origin,"began":round(before[1]),"ended":round(at),"seconds":round(at-before[1]),"result":verdict["reason"],"detail":verdict["detail"][:200],"wholeSeen":before[3]})+"\n")
            last[origin]=(verdict["reason"],at,at,False)
    time.sleep(5)
