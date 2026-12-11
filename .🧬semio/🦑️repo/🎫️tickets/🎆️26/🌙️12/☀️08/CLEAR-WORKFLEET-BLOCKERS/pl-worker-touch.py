import glob,json,os,sys,time
worker=sys.argv[1]; ticket=sys.argv[2]
name="pl-touch-%d"%int(time.time()); path=os.path.join(ticket,name+".txt"); t0=time.time()
open(path,"w").write("probe "+name+"\n")
pos=None
while time.time()-t0<180 and pos is None:
    for seg in sorted(glob.glob("/Users/Shared/semio-store/v1/origins/g1-server/segments/*.jsonl"))[-2:]:
        off=0
        for line in open(seg,"rb"):
            off+=len(line)
            if name.encode() in line and b'"put"' in line: pos=(int(os.path.basename(seg).split(".")[0]),off)
    if pos is None: time.sleep(1)
print("published after %.0f s at %s"%(time.time()-t0,pos))
done=None
while pos and time.time()-t0<420:
    try: c=json.load(open("/Users/Shared/semio-store/v1/origins/%s/attest.json"%worker))["cursors"].get("g1-server",{})
    except Exception: c={}
    if (c.get("segment",0),c.get("bytes",0))>=pos: done=time.time()-t0; break
    time.sleep(2)
print("%s cursor passed the probe after %s s"%(worker,"%.0f"%done if done else "not within 420"))
os.remove(path)
