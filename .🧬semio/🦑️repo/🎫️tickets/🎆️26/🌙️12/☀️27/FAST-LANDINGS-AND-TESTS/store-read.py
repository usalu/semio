#!/usr/bin/env python3
"""📥️ store-read.py <seconds> | note <hours>: how many megabytes each Mac has read from the hub's store in that time, by the hub's own NFS server (`nfsstat -u`), beside its requests a second and its sync's publish seconds. To see whether the slow Macs read the journals again and again (change-sets, 1 January 2027, 11:26). Counts ALL reading of a Mac, not the sync's alone. `note` writes one line for each Mac every five minutes into store-read.tsv: time, Mac, MB read a minute, requests a second, publish seconds of its last round. Names come from the address each Mac gives of itself, since the server's names are not theirs. Reads only, asks no Mac.
@see ../EVERY-WORKER-READY-AND-SELF-HEALING/store-requests.py"""
import glob,json,os,re,socket,subprocess,sys,time
O="/Users/Shared/semio-store/v1/origins/"
def J(p):
    try:return json.load(open(p,encoding="utf8"))
    except(OSError,ValueError):return {}
def parse(text):
    """🧮️ User address to (requests, bytes read, bytes written), all users of one address added."""
    out={}
    for l in text.split("\n"):
        a=l.split()
        if len(a)==6 and a[0].isdigit():out[a[5].lower()]=[x+int(y) for x,y in zip(out.get(a[5].lower(),[0,0,0]),a[:3])]
    return out
def names(hosts,find=socket.gethostbyname):
    """🏷️ The server's host names to Macs: by address, else by the name a Mac gives itself."""
    at={};own={}
    for f in glob.glob(O+"g1-m*/"):
        m=f.split("/")[-2]
        for a in re.findall(r"\b\d+\.\d+\.\d+\.\d+\b",json.dumps([J(f+"addresses.json"),J(f+"identity.json")])):at[a]=m
        for h in(J(f+"host.json").get("host"),J(f+"ready.json").get("host")):
            if isinstance(h,str):own[h.lower()]=m
    out={}
    for h in hosts:
        try:a=find(h)
        except OSError:a=None
        out[h]=at.get(a) or own.get(h) or (re.search(r"g1-m\d\d",h) or [h[:30]])[0]
    return out
def look():return parse(subprocess.run(["nfsstat","-u"],capture_output=True,text=True,timeout=20).stdout),time.time()
def between(a,b,n):
    r={}
    for k,v in b.items():x=[p-q for p,q in zip(v,a.get(k,v))];r[n[k]]=[p+q for p,q in zip(r.get(n[k],[0,0,0]),x)]
    return r
publish=lambda m:round((J(O+m+"/activity.json").get("stages") or {}).get("publish",0)/1000)
def main(sec):
    a,t=look();n=names(a);time.sleep(sec);b,u=look();n.update(names(set(b)-set(a)));d=u-t
    print(time.strftime("%T"),f"{d:.0f} s | Mac | MB read | MB/s | requests/s | publish s of the last round")
    for m,(q,rd,_) in sorted(between(a,b,n).items(),key=lambda i:-i[1][1]):
        if q:print(f"{m:30}",f"{rd/1e6:9.0f} {rd/1e6/d:7.1f} {q/d:7.0f}",publish(m))
def note(hours):
    a,t=look();n=names(a);end=time.time()+3600*hours
    while time.time()<end:
        time.sleep(300);b,u=look();n.update(names(set(b)-set(n)));d=u-t
        with open(os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/store-read.tsv","a",encoding="utf8") as o:
            for m,(q,rd,_) in sorted(between(a,b,n).items()):
                if q:o.write(f"{time.strftime('%Y-%m-%d %H:%M')}\t{m}\t{rd/1e6/d*60:.0f}\t{q/d:.0f}\t{publish(m)}\n")
        a,t=b,u
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert parse("  5 10 0 0:00:00 root A.b\n 2 7 1 0:00:00 ueli a.B\nRequests x\n")=={"a.b":[7,17,1]};print("all good")
    elif sys.argv[1:2]==["note"]:note(float(sys.argv[2]))
    else:main(int(sys.argv[1])) if len(sys.argv)==2 else print(__doc__)
