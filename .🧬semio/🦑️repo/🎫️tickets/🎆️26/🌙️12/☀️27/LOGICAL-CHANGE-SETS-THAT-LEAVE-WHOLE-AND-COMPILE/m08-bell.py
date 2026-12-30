"""🔔️ Ends with a line as soon as g1-m08 sends anything: its journal in the store has not grown since 20 December. Waits up to 20 s more to say whether it is a burst (more than 20 files). Every session starts its own in the background. Reads only. Usage: python3 -I m08-bell.py [seconds=36000] [origin=g1-m08]"""
import glob,json,os,sys,time
O="/Users/Shared/semio-store/v1/origins/"+(sys.argv[2] if len(sys.argv)>2 else "g1-m08")+"/segments/";end=time.time()+float(sys.argv[1] if len(sys.argv)>1 else 36000);size=lambda:{f:os.path.getsize(f) for f in glob.glob(O+"*.jsonl") if "/._" not in f};first=size()
def new():
    rows=[]
    for f,z in size().items():
        a=first.get(f,0)
        if z>a:
            with open(f,"rb") as h:h.seek(a);rows+=[json.loads(l) for l in h.read().split(b"\n")[:-1] if l]
    return rows
while time.time()<end:
    if sum(size().values())>sum(first.values()):
        for _ in range(5):
            r=new()
            if len(r)>20:break
            time.sleep(4)
        print(time.strftime("%T"),"RING:",len(r),"entries,",sum(x["operation"]=="delete" for x in r),"deletions; first",r[0]["path"][-120:] if r else "(line not whole yet)");raise SystemExit(0)
    time.sleep(3)
print("quiet")
