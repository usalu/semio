"""⏮️ Counts in the copy `<mac>-unsent.sqlite` the own files (no journal knows the text for that path) written before a reset was ordered: these are set aside and replaced while the reset is open. Secures from the copy what is not secured yet. Reads nothing on the Mac. Usage: in-danger-by-reset.py <m22> "<yyyy-mm-dd HH:MM:SS>" <out.tsv>"""
import collections,glob,hashlib,json,os,re,sqlite3,sys,time,zlib
m,out=sys.argv[1],os.path.abspath(sys.argv[3]);mark=time.mktime(time.strptime(sys.argv[2],"%Y-%m-%d %H:%M:%S"))*1000;L=os.path.expanduser("~/.local/share/semio/");d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True);F=list(d.execute("select path,sha256,bytes,mtime_ms from files"));P={f[0] for f in F};K=collections.defaultdict(set);head={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in P:
            try:e=json.loads(l)
            except ValueError:continue
            if e.get("sha256"):K[p].add(e["sha256"])
            if p not in head or e["hlc"]>head[p][0]:head[p]=(e["hlc"],e["operation"])
S={n for r in("own-texts-secured","set-aside-secured") for x in os.listdir(L+r) if os.path.isdir(L+r+"/"+x) for n in os.listdir(L+r+"/"+x) if re.fullmatch("[0-9a-f]{64}",n)};D=L+"own-texts-secured/g1-"+m+"/";os.makedirs(D,exist_ok=True,mode=0o700);C=collections.Counter();X=[]
SECRET=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bsk-ant-[A-Za-z0-9_-]{20,}|\bghp_[A-Za-z0-9]{30,}")
for p,s,b,t in F:
    own=s not in K[p];h=head.get(p);C[("own" if own else "sent","before" if t<mark else "after")]+=1
    if own and t<mark:
        ok=s in S
        if not ok:
            z=d.execute("select z from texts where sha256=?",(s,)).fetchone()
            if z:
                x=zlib.decompress(z[0])
                if hashlib.sha256(x).hexdigest()==s and not SECRET.search(x):open(D+s,"wb").write(x);open(D+s+".path","w").write(p);S.add(s);ok=True
        X.append((t,b,s,"fleet has another version" if h and h[1]=="put" else "fleet has no such file","yes" if ok else "no",p))
open(out,"w").write("written\tmtime_ms\tbytes\tsum\tkind\tsecured\tpath\n"+"".join(time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(x[0]/1000))+"\t"+str(x[0])+"\t"+"\t".join(map(str,x[1:]))+"\n" for x in sorted(X)))
print(time.strftime("%T"),m,"paths",len(F),dict(C),"| IN DANGER",len(X),dict(collections.Counter(x[3] for x in X)),"secured",sum(x[4]=="yes" for x in X),"copy of",time.strftime("%d. %H:%M",time.localtime(os.path.getmtime(L+m+"-unsent.sqlite"))))
