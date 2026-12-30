"""🧮️ For sorted unsent texts: how many lines are the machine's own (not in the older version it started from) and still missing on live, and is every text saved with a matching checksum? Groups: A older state or nothing of its own left (own missing lines 0); B own lines that live lacks; D own lines, but the join would also drop lines of others the machine may never have received; C unclear (no near older version, binary, conflict without a readable base). Reads only. Usage: python3 -I own-lines.py <m08-tools> <m08>"""
import collections,csv,hashlib,json,os,sqlite3,sys,time,zlib
name,m=sys.argv[1:3];L=os.path.expanduser("~/.local/share/semio/");U=L+"unsealed-2026-12-29/";R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/blobs/";rows=json.load(open(L+name+"-sorted.json"));d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True);J={(r["path"],r.get("sha256")):r.get("text") for r in json.load(open(U+m+".judged.json"))}
import glob,subprocess
def text(p,s):
    z=d.execute("select z from texts where sha256=?",(s,)).fetchone()
    if z:return zlib.decompress(z[0])
    for f in(J.get((p,s)),U+"texts/"+s,S+s[:2]+"/"+s):
        if f and os.path.isfile(f):return open(f,"rb").read()
def full(k,p):
    if k=="head":
        r=subprocess.run(["git","-c","core.fsmonitor=false","show","HEAD:"+p],cwd=R,capture_output=True,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"});return r.stdout if r.returncode==0 else None
    g=glob.glob(S+k[:2]+"/"+k+"*");return open(g[0],"rb").read() if g else None
lines=lambda b:collections.Counter(x.strip() for x in b.decode("utf8","replace").split("\n") if x.strip());out=[];saved=bad=0
for r in rows:
    b=text(r["path"],r["sha256"])
    if b is not None and hashlib.sha256(b).hexdigest()==r["sha256"]:saved+=1
    else:bad+=1;print("NOT SAVED",r["path"])
    live=open(R+r["path"],"rb").read() if os.path.isfile(R+r["path"]) else None;state=r["state"];own=lack=None
    if state in("on-live","fleet-had-it","contained"):g="A"
    elif state in("new-file","removed-since"):g="B" if state=="new-file" else "C"
    else:
        base=full(r["base"],r["path"]) if r.get("base") else None
        if base is None or b is None or b"\0" in b[:8000]:g="C"
        else:
            o=lines(b)-lines(base);x=o-lines(live);own=sum(o.values());lack=sum(x.values());cut=sum((lines(base)-lines(b)).values());g="C" if state=="no-base" else "D" if state=="join-in-doubt" and lack else "A" if lack==0 and state!="clean-join" else "B" if lack else "B-removes"
    out.append((g,state,r["path"],r["sha256"],(r["live"]or""),time.strftime("%d %b %H:%M",time.localtime(r["time"]/1000)),own if own is not None else "",lack if lack is not None else "",",".join(r.get("newer-by",[]))))
with open(f"{os.path.dirname(os.path.abspath(__file__))}/unsent/{name}.tsv","w") as f:
    w=csv.writer(f,delimiter="\t");w.writerow(["group","state","path","text there","live","written there","own lines","own lines live lacks","newer by"]);w.writerows(sorted(out))
c=collections.Counter(x[0] for x in out);print(name,len(out),dict(c),"| saved and verified",saved,"not",bad)
B=[x for x in out if x[0]=="B" and x[7]!=""];import statistics;print("B with older version:",len(B),"middle of missing own lines",statistics.median([x[7] for x in B]),"with 3 or fewer",sum(x[7]<=3 for x in B),"over 50",sum(x[7]>50 for x in B));print("B by day",sorted(collections.Counter(x[5][:6] for x in out if x[0]=="B").items()))
print([ (x[2][-70:],x[7]) for x in sorted(B,key=lambda x:-x[7])[:8]])
