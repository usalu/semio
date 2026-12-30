"""🧬️ For texts whose join is in doubt or conflicts: tries every older version of the file (journals and git) as the common ancestor and ranks the joins: no conflict first, then fewest live lines dropped, then most own lines kept. Prints the best; --write puts it to <out>/tree. Usage: python3 -I try-bases.py <name of sorted, e.g. m08-tools> <m08> <pattern of paths> [--write=<folder>]"""
import collections,glob,hashlib,json,os,re,sqlite3,subprocess,sys,tempfile,zlib
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
name,m,pat=sys.argv[1:4];out=next((a[8:] for a in sys.argv if a.startswith("--write=")),None);L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True);rows=[r for r in json.load(open(L+name+"-sorted.json")) if r["state"] in("join-in-doubt","conflict","no-base") and re.search(pat,r["path"])];P={r["path"] for r in rows};H=collections.defaultdict(dict);env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"}
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in P and '"operation":"put"' in l:e=json.loads(l);H[p][e["sha256"]]=e["hlc"]+" "+f.split("/")[-3]
ln=lambda b:collections.Counter(x.strip() for x in b.decode("utf8","replace").split("\n") if x.strip());T=tempfile.mkdtemp()+"/"
for r in rows:
    p=r["path"];z=d.execute("select z from texts where sha256=?",(r["sha256"],)).fetchone();b=zlib.decompress(z[0]);live=open(R+p,"rb").read();V={}
    for s,w in H[p].items():
        f=f"{S}blobs/{s[:2]}/{s}"
        if os.path.isfile(f):V[w[14:]+" "+s[:8]]=open(f,"rb").read()
    log=subprocess.run(["git","-c","core.fsmonitor=false","log","--format=%h","-n","25","HEAD","--",p],cwd=R,capture_output=True,text=True,timeout=60,env=env).stdout.split()
    for c in log:
        x=subprocess.run(["git","show",f"{c}:{p}"],cwd=R,capture_output=True,env=env)
        if x.returncode==0:V["git "+c]=x.stdout
    best=[]
    for k,o in V.items():
        for n,t in(("l",live),("o",o),("t",b)):open(T+n,"wb").write(t)
        g=subprocess.run(["git","merge-file","-p",T+"l",T+"o",T+"t"],capture_output=True);j=g.stdout;own=ln(b)-ln(o);best.append((g.returncode,sum((ln(live)-ln(j)).values()),sum((own-ln(j)).values()),-sum((ln(j)-ln(live)).values()),k,j))
    best.sort(key=lambda x:x[:4]);n=best[0] if best else None;print("##",p.split("/🔨️modules/")[-1][-90:],r["state"],"versions",len(V));[print("   conflicts",x[0],"live lines dropped",x[1],"own lines missing",x[2],"added",-x[3],"base",x[4]) for x in best[:3]]
    if out and n and n[0]==0:q=out+"/tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(n[5])
