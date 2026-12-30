"""🧾️ Compares <m>-lost.sqlite with the machine's own list, asked anew: every round there, every saved text unpacked and hashed again against the checksum of the machine's record. Rounds over the gate's limit are looked for by checksum in the hub's store, on live and in git. Reads only; prints counts, exit 1 when anything is open.
Usage: python3 -I lost-check.py <m03>"""
import collections,hashlib,json,os,sqlite3,subprocess,sys,time,zlib
m=sys.argv[1];R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off","GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false"};d=sqlite3.connect("file:"+os.path.expanduser("~/.local/share/semio/")+m+"-lost.sqlite?mode=ro",uri=True,timeout=120)
def ask(q):
    for _ in range(8):
        try:
            o=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"lost","--input=-","--json","--language=en"],input=json.dumps(q).encode(),capture_output=True,timeout=240,cwd=R,env=env).stdout.decode("utf8","replace");return json.JSONDecoder().raw_decode(o[o.index('{"'):])[0]["result"]
        except(ValueError,KeyError,subprocess.TimeoutExpired):time.sleep(20)
    raise SystemExit("no answer")
A={};after="";refused=0
while True:
    r=ask({"op":"list","sinceMs":0,"after":after,"limit":100000});refused=max(refused,r.get("refused") or 0)
    for x in r["rows"]:A[x["round"]]=x
    if not r.get("next"):break
    after=r["next"]
B={r:(p,s,v,e) for r,p,s,v,e in d.execute("select round,path,sha256,saved,error from rounds")};c=collections.Counter();bad=[];big=[]
for r,x in A.items():
    if r not in B:c["not in the copy"]+=1;bad.append(("missing",r,x.get("path")));continue
    p,s,v,e=B[r]
    if not v:big.append((r,x));continue
    z=d.execute("select z from texts where sha256=?",(s,)).fetchone();h=hashlib.sha256(zlib.decompress(z[0])).hexdigest() if z else None
    k="equal to the record" if h==x.get("sha256") else "no checksum in the record" if not x.get("sha256") else "DIFFERS";c[k]+=1
    if k!="equal to the record":bad.append((k,r,p))
print(time.strftime("%T"),"on",m,len(A),"refused by its own list",refused,"| in the copy",len(B),"| gone there since",len(set(B)-set(A)),"|",dict(c),"| not saved",len(big));[print("  ",*b) for b in bad[:20]]
sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest();o=collections.Counter();open_=[]
for r,x in big:
    s=x.get("sha256");p=x["path"]
    if s and os.path.isfile(f"{S}blobs/{s[:2]}/{s}"):k="in the store"
    elif s and os.path.isfile(R+p) and sha(R+p)==s:k="same on live"
    else:
        k=None
        for g in subprocess.run(["git","log","--since=2026-09-01","--format=%H","--",p],cwd=R,capture_output=True,text=True,env=env).stdout.split():
            t=subprocess.run(["git","cat-file","blob",g+":"+p],cwd=R,capture_output=True,env=env).stdout
            if hashlib.sha256(t).hexdigest()==s:k="in git";break
    o[k or "ONLY ON "+m]+=1
    if not k:open_.append((r,p,x.get("bytes"),s))
print("over the limit:",dict(o));[print("  ",*x) for x in open_];sys.exit(bool(bad or open_))
