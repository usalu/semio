import json,time,sys,collections
out=open("🗑️generated/beat-samples.jsonl","a",encoding="utf8")
end=time.time()+float(sys.argv[1])
while time.time()<end:
    try:
        b=json.load(open("C:/semio/.cache/f/boot/beat.json",encoding="utf8"))
        try: p=json.load(open("S:/v1/origins/g1-m05/phase.json",encoding="utf8"))
        except Exception: p={}
        out.write(json.dumps({"t":time.strftime("%H:%M:%S"),"pid":b.get("pid"),"lag":b.get("lagMs"),"act":b.get("activity"),"turns":b.get("turns"),"mem":b.get("memory",{}).get("footprintMegabytes"),"longest":b.get("longestMs"),"longestAct":b.get("longestActivity"),"phases":[x.get("label",x) if isinstance(x,dict) else x for x in (p.get("awaits") or p.get("phases") or [])][:4],"queued":p.get("queued")})+"\n");out.flush()
    except Exception as e:
        out.write(json.dumps({"err":str(e)})+"\n");out.flush()
    time.sleep(1)
