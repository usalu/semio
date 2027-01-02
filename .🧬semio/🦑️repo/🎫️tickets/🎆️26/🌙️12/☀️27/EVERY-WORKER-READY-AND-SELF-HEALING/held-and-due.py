"""⏳️ Saves of other Macs that the sync holds because they were made on an older text, and applies six hours after they were sent if nobody published anything newer for that path. Compares the last word of each path in the journals of the last six and a half hours with live. One line per text with the time it comes due. Reads only. `watch <hours> <log>` looks every five minutes and rings once per text, as early as it is seen (from two minutes after it was sent, so that what is only on its way is left out). Usage: held-and-due.py once | watch <hours> <log>"""
import glob,hashlib,json,os,sys,time
L="/Users/ueli/Documents/semio/";H=6*3600;F=lambda t:time.strftime("%H:%M:%S",time.localtime(t))
def held(now):
    P={}
    for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        if "/._" in f or os.path.getmtime(f)<now-H-1800:continue
        o=f.split("/")[6]
        with open(f,encoding="utf8",errors="replace") as h:
            for l in h:
                try:d=json.loads(l)
                except ValueError:continue
                t=int(d.get("hlc","0")[:13] or 0)/1000;p=d.get("path")
                if p and t>now-H-1800 and (p not in P or t>P[p][0]):P[p]=(t,o,d.get("operation"),d.get("sha256"))
    out=[]
    for p,(t,o,k,s) in P.items():
        if o=="g1-server" or k!="put" or now-t<120:continue
        try:x=hashlib.sha256(open(L+p,"rb").read()).hexdigest()
        except OSError:x=None
        if x!=s:out.append((t+H,o,p,s,"live has another text" if x else "live has no such file"))
    return sorted(out)
if sys.argv[1]=="once":
    R=held(time.time());print(F(time.time()),len(R),"held or on their way")
    for d,o,p,s,w in R:print("due",F(d),o,w,s[:10],p)
else:
    end=time.time()+float(sys.argv[2])*3600;seen=set();log=open(sys.argv[3],"a",encoding="utf8")
    while time.time()<end:
        for d,o,p,s,w in held(time.time()):
            if (p,s) in seen:continue
            seen.add((p,s));l=f"{F(time.time())} HELD {o} due {F(d)} {w} {s[:10]} {p}";log.write(l+"\n");log.flush();print(l,flush=True)
        time.sleep(300)
