"""🔌️ The hub's NFS connections by worker and state, one row a minute until <HH:MM>. Reads the system's table only. usage: nfsd-connections.py now | <HH:MM> <file>"""
import collections,json,os,re,subprocess,sys,time
S="/Users/Shared/semio-store/v1/fleet/mesh/";names={}
for a,_,f in os.walk(S):
    for n in f:
        if n.endswith(".json") and not n.startswith("._"):
            try:d=json.load(open(a+"/"+n))
            except (OSError,ValueError):continue
            if isinstance(d,dict) and "originId" in d:
                for x in d.get("addresses") or []:
                    x=x if isinstance(x,str) else x.get("address","")
                    names.setdefault(x,d["originId"])
def look():
    c=collections.defaultdict(collections.Counter)
    for l in subprocess.run(["netstat","-anp","tcp"],capture_output=True,text=True).stdout.splitlines():
        p=l.split()
        if len(p)>5 and p[3].endswith(".2049") and p[5]!="LISTEN":ip=p[4].rsplit(".",1)[0];c[names.get(ip,ip)][p[5]]+=1;c[names.get(ip,ip)]["unread"]+=int(p[1])
    return c
if sys.argv[1]=="now":
    c=look()
    for k in sorted(c,key=lambda k:-c[k]["CLOSE_WAIT"]):print(f"{k:16}",dict(c[k]))
    t=sum(c.values(),collections.Counter());print("all",dict(t))
else:
    while time.strftime("%H:%M")<sys.argv[1]:
        c=look();t=sum(c.values(),collections.Counter());open(sys.argv[2],"a").write(time.strftime("%H:%M:%S")+f"\t{t['ESTABLISHED']}\t{t['CLOSE_WAIT']}\t"+",".join(f"{k}:{v['CLOSE_WAIT']}" for k,v in sorted(c.items()))+"\n");time.sleep(60)
