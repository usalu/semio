"""🎬️ Follows one stage of the readiness role on some Macs, from their published records: writes each change of stage, state, attempts or exit, with the last lines when it is red. A start is the first record that shows the stage without waiting, an end the first later record that shows another stage; both are as exact as the records are (they are written every 15 to 240 seconds). Ends with RING after the first end of a run that began after <HH:MM:SS>, red or green, or after <hours>. Usage: stage-watch.py <stage> <HH:MM:SS> <hours> <log> <g1-m10> …"""
import json,os,sys,time
stage,since,hours,log=sys.argv[1:5];M=sys.argv[5:];S="/Users/Shared/semio-store/v1/origins/";t0=time.time();h,m,s=map(int,since.split(":"));n=time.localtime();since=time.mktime((n.tm_year,n.tm_mon,n.tm_mday,h,m,s,0,0,-1));last={};run={};out=open(log,"a",encoding="utf8")
def say(*x):
    l=" ".join(map(str,(time.strftime("%T"),*x)));print(l,flush=True);out.write(l+"\n");out.flush()
while time.time()-t0<float(hours)*3600:
    for o in M:
        try:j=json.load(open(S+o+"/ready.json"))
        except (OSError,ValueError):continue
        at=(j.get("updatedMs") or 0)/1000;why=(j.get("reason") or {}).get("code");text=(j.get("reason") or {}).get("en") or "";waits="waiting" in text or "it waits" in text
        k=(j.get("stage"),j.get("state"),j.get("attempts"),j.get("exit"),why,waits)
        if last.get(o)!=k:
            last[o]=k;say(o,"record",time.strftime("%T",time.localtime(at)),"stage",k[0],"state",k[1],"attempts",k[2],"exit",k[3],why or "-","WAITS" if waits else "",text[:160])
        here=j.get("stage")==stage
        if here and not waits and j.get("exit") is None and o not in run and at>since:run[o]=at;say(o,"STARTS",stage,time.strftime("%T",time.localtime(at)))
        red=o in run and here and j.get("exit") not in(None,0)
        if o in run and (red or not here):
            bad=red or stage in json.dumps(j.get("degraded") or {})[:300];say("RING",o,stage,"from",time.strftime("%T",time.localtime(run[o])),"to",time.strftime("%T",time.localtime(at)),"RED, exit "+str(j.get("exit")) if bad else "through; now at "+str(j.get("stage")),"| last lines:",json.dumps(j.get("tail"),ensure_ascii=False)[-1500:] if bad else "");sys.exit()
    time.sleep(3)
say("run out without a run of",stage)
