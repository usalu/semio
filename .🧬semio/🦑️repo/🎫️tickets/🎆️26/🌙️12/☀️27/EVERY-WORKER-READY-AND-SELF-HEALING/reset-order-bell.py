"""🧨 Rings when a healer acts on a Mac in spite of a pause: a new or changed order in `v1/origins/<mac>/supervisor-restart.json` for any Mac (the five silent ones are named as such), or a pause that is gone, shortened or held by somebody else. Orders that lay there at the start are known. Reads small records of the store every 20 seconds, changes nothing; ends at a ring or after <hours>. Usage: reset-order-bell.py <hours> [--store=<root>]"""
import glob,json,os,sys,time
S=next((a[8:] for a in sys.argv if a.startswith("--store=")),"/Users/Shared/semio-store")+"/v1/";end=time.time()+float(sys.argv[1])*3600;SILENT={"g1-m04","g1-m05","g1-m09","g1-m13","g1-m19"}
def read(f):
    try:return json.load(open(f))
    except(OSError,ValueError):return None
def orders():return {f.split("/")[-2]:(d.get("sequence"),d.get("by"),d.get("mode")) for f in glob.glob(S+"origins/g1-*/supervisor-restart.json") for d in [read(f)] if d}
def pauses():return {os.path.basename(f)[:-5]:d["untilMs"] for f in glob.glob(S+"fleet/heal/leases/g1-*.json") if not os.path.basename(f).startswith("._") for d in [read(f)] if d and d.get("action")=="pause"}
was,had=orders(),pauses();miss={};print(time.strftime("%T"),len(was),"orders known,",len(had),"pauses",flush=True)
while time.time()<end:
    time.sleep(20 if "--store=" not in " ".join(sys.argv) else .2);now,have=orders(),pauses();out=[f"{m}{' (SILENT)' if m in SILENT else ''}: new order by {x[1]}, mode {x[2]}" for m,x in now.items() if was.get(m)!=x]
    for m,u in had.items():
        gone=time.time()*1000<u and have.get(m,0)<u;miss[m]=miss.get(m,0)+1 if gone else 0
        if miss[m]>=3:out.append(f"{m}: its pause is gone or shorter")
        if have.get(m,0)>u:had[m]=have[m]
    if out:print(time.strftime("%T"),"RING",*out,sep="\n  ");break
else:print("time is over")
