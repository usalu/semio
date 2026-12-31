"""⚖️ Compares the sync rounds of g1-m18 before and after a batch landing with those of g1-m21 and g1-m15, and counts whether the landed files are still copied into the store again. Reads the hub only. Usage: python3 -I trial-compare.py <stage> <HH:MM:SS landed> <rounds to wait for>"""
import json,os,sys,time
F="🗑️generated/rounds-2026-12-31-evening.jsonl";H=os.path.expanduser("~/.local/share/semio/");T0=time.mktime(time.strptime("2026-12-31 "+sys.argv[2],"%Y-%m-%d %H:%M:%S"));want=int(sys.argv[3]);end=time.time()+1700
b=set(json.load(open(H+sys.argv[1]+"/stage.json"))["bases"]);n=json.load(open(H+"m18-waiting-now.json"))
def blob(h):
    try:return os.stat("/Users/Shared/semio-store/v1/blobs/"+h[:2]+"/"+h).st_mtime
    except OSError:return 0
mine=[x["sha256"] for x in n if x["path"] in b];rest=[x["sha256"] for x in n if x["path"] not in b and not os.path.exists("/Users/ueli/Documents/semio/"+x["path"])]
rounds=lambda:[json.loads(l) for l in open(F)]
while time.time()<end:
    R=rounds()
    if len([x for x in R if x["machine"]=="g1-m18" and x["at"]-x["seconds"]>T0])>=want:break
    time.sleep(15)
for m in("g1-m18","g1-m21","g1-m15"):
    r=[x for x in R if x["machine"]==m];print(m,"before",[x["seconds"] for x in r if x["at"]-x["seconds"]<=T0],"| after",[x["seconds"] for x in r if x["at"]-x["seconds"]>T0],"| waiting in",[x["in"] for x in r][::max(1,len(r)//6)])
t=time.time();c=lambda L,s:sum(t-blob(h)<s for h in L)
print(time.strftime("%T"),"copied again in the last 4 min: landed",c(mine,240),"of",len(mine),"| not landed",c(rest,240),"of",len(rest))
