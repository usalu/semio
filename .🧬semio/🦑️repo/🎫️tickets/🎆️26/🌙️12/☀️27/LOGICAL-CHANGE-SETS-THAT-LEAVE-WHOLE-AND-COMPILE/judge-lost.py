"""⚖️ Sorts the set-aside texts of <m>-lost.sqlite by machine, in this order: same as live; old state (this very text was published or committed once, all commits since September); contained (every line of it is on live today); known lines (each line was published or committed at some time, only the mixture is new); else CANDIDATE, with the number of its lines that no published and no committed text of the path ever held. A candidate can still be an old state of the fleet that nobody committed: the machine cannot tell, a reader must. The missing lines are assigned to the patches of the ticket of 21 December that add them. Reads the hub only; writes <m>-lost-judged.tsv in this folder.
Usage: python3 -I judge-lost.py <m03> ["27 01:49" "27 02:35"]"""
import collections,csv,glob,hashlib,json,os,re,sqlite3,subprocess,sys,time,zlib
C=os.path.dirname(os.path.abspath(__file__))+"/";m=sys.argv[1];a,b=[time.mktime(time.strptime("2026-12-"+x,"%Y-%m-%d %H:%M"))*1000 for x in(sys.argv[2:4] if len(sys.argv)>3 else("01 00:00","31 23:00"))];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";env={**os.environ,"GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false"}
d=sqlite3.connect("file:"+L+m+"-lost.sqlite?mode=ro",uri=True,timeout=120);W=[x for x in d.execute("select round,path,written_ms,sha256 from rounds where saved=1 and written_ms between ? and ? order by path",(a,b))];P={x[1] for x in W};V=collections.defaultdict(set)
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in P:
            j=l.find('"sha256":"')
            if j>=0:V[p].add(l[j+10:j+74])
lines=lambda t:{x.strip() for x in t.split("\n") if len(x.strip())>7}
def blob(s):
    try:return open(f"{S}blobs/{s[:2]}/{s}",encoding="utf8").read()
    except(OSError,UnicodeDecodeError):return None
G=collections.defaultdict(set);GS=collections.defaultdict(set);ids=collections.defaultdict(set);n=0
p=subprocess.Popen(["git","-c","core.quotePath=false","log","--since=2026-09-01","--raw","--no-abbrev","--no-renames","-m","-z","--format="],cwd=R,stdout=subprocess.PIPE,env=env);f=p.stdout.read().split(b"\0");p.wait();n=p.returncode
for k in range(len(f)-1):
    h=f[k].strip()
    if h.startswith(b":"):
        q=f[k+1].decode("utf8","replace")
        if q in P:
            for x in h.split(b" ")[2:4]:
                if x.strip(b"0"):ids[x].add(q)
u=list(ids)
for k in range(0,len(u),2000):
    part=u[k:k+2000];r=subprocess.run(["git","cat-file","--batch"],cwd=R,input=b"\n".join(part)+b"\n",capture_output=True,env=env).stdout;i=0
    for x in part:
        e=r.index(b"\n",i);h=r[i:e].split(b" ")
        if not h[-1].isdigit():i=e+1;continue
        z=int(h[-1]);y=r[e+1:e+1+z];i=e+2+z;s=hashlib.sha256(y).hexdigest();l=lines(y.decode("utf8","replace"))
        for q in ids[x]:G[q]|=l;GS[q].add(s)
print(time.strftime("%T"),"git exit",n,"versions",len(u),"of paths",len(G),flush=True)
patch=collections.defaultdict(set)
for f in glob.glob(R+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/**/*.patch",recursive=True):
    cur=None
    for l in open(f,encoding="utf8",errors="replace"):
        if l.startswith("+++ "):cur=re.sub(r"^b/","",l[4:].rstrip("\n").split("\t")[0])
        elif cur in P and l.startswith("+") and len(l.strip())>12:patch[cur,l[1:].strip()].add(os.path.splitext(os.path.basename(f))[0])
print(time.strftime("%T"),"texts",len(W),"paths with published texts",len(V),flush=True);C1=collections.Counter();size=collections.Counter();rows=[]
for r,p,w,s in W:
    z=d.execute("select z from texts where sha256=?",(s,)).fetchone()
    try:t=zlib.decompress(z[0]).decode()
    except(UnicodeDecodeError,TypeError):C1["binary or no text"]+=1;continue
    old=set(G.get(p,()))
    for v in V.get(p,()):
        if v!=s:old|=lines(blob(v) or "")
    live=open(R+p,encoding="utf8",errors="replace").read() if os.path.isfile(R+p) else None;mine=lines(t);now=lines(live or "");own=mine-old-now;have=0
    k="same as live" if live==t else "old state" if s in V.get(p,()) or s in GS.get(p,()) else "contained" if live is not None and mine<=now else "known lines" if not own else "candidate"+(", no file on live" if live is None else "")
    C1[k]+=1;size[k]+=len(own);who=collections.Counter(x for l in own-now for x in patch.get((p,l),()));rows.append((k,len(own),len(mine),p,"; ".join(f"{n} {c}" for n,c in who.most_common(3)),time.strftime("%d %H:%M",time.localtime(w/1000)),r))
rows.sort(key=lambda x:(x[0],x[3]))
with open(C+m+"-lost-judged.tsv","w",encoding="utf8") as f:
    print("state","lines nobody published","lines of the text","path","patches that add the missing lines","set aside","round",sep="\t",file=f);[print(*x,sep="\t",file=f) for x in rows]
print(dict(C1));print("lines nobody published",dict(size));Q=[x for x in rows if x[0].startswith("candidate")];print("candidates",len(Q),"| by own lines: 1-3",sum(x[1]<4 for x in Q),"4-20",sum(4<=x[1]<=20 for x in Q),"over 20",sum(x[1]>20 for x in Q),"| tickets",sum("🎫️tickets" in x[3] for x in Q),"| lines in a patch of 21 December",sum(bool(x[4]) for x in Q),"| no text of the path ever committed or published",sum(not G.get(x[3]) and not V.get(x[3]) for x in Q));T=collections.Counter()
for k,o,h,p,w,*_ in rows:
    if k.startswith("candidate"):T[(w.split(";")[0].rsplit(" ",1)[0] if w else "(no patch) "+re.sub(r"[^\x00-\x7f/]","","/".join(p.split("/")[3:7])))]+=1
[print("  ",c,n) for n,c in T.most_common(40)]
