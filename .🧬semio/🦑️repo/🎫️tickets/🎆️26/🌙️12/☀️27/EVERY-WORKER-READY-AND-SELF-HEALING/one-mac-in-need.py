"""🫁️ Watches one overloaded Mac sparingly: memory, swap, free disk and load from what it publishes every 20 seconds, and ONE question to it every ten minutes (verb `listing` of one folder) for size and time of one file whose only copy lies there. RING, then the end: the file changed in size or is gone; free disk below 10 GiB; no record for four minutes; pressure critical for three minutes; or BETTER: swap below 30 GB and never critical for ten minutes. Usage: one-mac-in-need.py <m21> <hours> <log> <path of the file> [<bytes>] | test"""
import json,os,struct,subprocess,sys,time
def judge(H,now):
    """⚖️ The word for a history of (time, age of the record, free GiB, swap MB, pressure), or None."""
    t,age,free,swap,p=H[-1]
    if age>240:return f"SILENT, its last record is {age:.0f} s old"
    if free<10:return f"DISK {free:.1f} GiB free"
    last=lambda s:[x for x in H if now-x[0]<=s];full=lambda s:now-H[0][0]>=s
    if full(180) and all(x[4]=="critical" for x in last(180)):return f"CRITICAL for three minutes, swap {swap} MB"
    if full(600) and all(x[3]<30000 and x[4]!="critical" for x in last(600)):return f"BETTER, swap {swap} MB, ten minutes not critical"
    return None
def load(m):
    """🏋️ The newest published load."""
    try:
        b=open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/metrics/t1.ring","rb").read();w,step,slots,series,nb,sb,off=struct.unpack_from("<7I",b,4);i=b[64:64+nb].decode().split("\n").index("host.cpu.load");R=[]
        for k in range(slots):
            o=off+k*sb;t=struct.unpack_from("<Q",b,o)[0]
            if t and struct.unpack_from("<I",b,o+8+i*36)[0]:R.append((t,struct.unpack_from("<d",b,o+8+i*36+28)[0]))
        return round(max(R)[1],1)
    except Exception:return None
def look(m,path):
    """❓️ The one question: (bytes, time) of the file, "gone", or None without an answer."""
    d,n=path.rsplit("/",1)
    try:
        q=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--input=-","--json","--language=en"],input=json.dumps({"dirs":[d]},ensure_ascii=False),capture_output=True,text=True,timeout=120).stdout;r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]
        E=r["result"]["rows"][0]["entries"]
    except Exception:return None
    return next(((e[2],time.strftime("%d.%m. %T",time.localtime(e[3]/1000))) for e in E if e[0]==n),"gone")
def test():
    """🧪️ Each word once, and silence in between."""
    f=lambda n,**k:[(20*i,k.get("age",5),k.get("free",90),k.get("swap",42000),k.get("p","warn")) for i in range(n)]
    g=lambda H:(judge(H,H[-1][0]) or "").split(" ")[0].strip(",")
    assert [g(f(40)),g(f(2,age=300)),g(f(2,free=9)),g(f(5,p="critical")),g(f(10,p="critical")),g(f(20,swap=20000)),g(f(31,swap=20000)),g(f(31,swap=20000)[:-1]+[(600,5,90,31000,"warn")])]==["","SILENT","DISK","","CRITICAL","","BETTER",""];print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test();sys.exit(0)
    m,hours,log,path=sys.argv[1:5];size=int(sys.argv[5]) if len(sys.argv)>5 else None;end=time.time()+float(hours)*3600;H=[];asked=0
    def say(*x):
        with open(log,"a") as h:print(time.strftime("%d. %T"),*x,file=h)
        print(time.strftime("%d. %T"),*x,flush=True)
    while time.time()<end:
        now=time.time()
        try:h=json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/host.json"));H=(H+[(now,now-h["atMs"]/1000,h["disk"]["freeBytes"]/2**30,h["memory"]["swapUsedMegabytes"],h["memory"]["pressure"])])[-60:]
        except (OSError,ValueError):pass
        if now-asked>=600 and H:
            asked=now;f=look(m,path);say("swap",H[-1][3],"MB | pressure",H[-1][4],"| load",load(m),"| free GiB",round(H[-1][2],1),"| the file",f or "no answer")
            if f=="gone":say("RING the file is gone");sys.exit(0)
            if f and size and f[0]!=size:say("RING the file has",f[0],"bytes instead of",size,"written",f[1]);sys.exit(0)
            size=size or (f[0] if f else None)
        w=H and judge(H,now)
        if w:say("RING",w);sys.exit(0)
        time.sleep(20)
