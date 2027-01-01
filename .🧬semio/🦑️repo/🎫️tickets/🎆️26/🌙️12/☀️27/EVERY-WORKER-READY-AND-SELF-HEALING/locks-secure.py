"""🔐️ Secures the `Cargo.lock` files of some Macs: takes every lock path known on the hub, in the lists of unsent texts and in a walk, asks each Mac for size and time (verb `listing`), reads those up to 1 MiB (verb `read`; nothing changes there), checks and keeps every text that differs from live as `own-texts-secured/<mac>/<sum>`, and lists the larger ones by size only. One question at a time with a pause. Usage: locks-secure.py <out.tsv> <g1-m02>…"""
import base64,collections,glob,hashlib,json,os,subprocess,sys,time
R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");os.environ["SEMIO_LANGUAGE"]="en";MAX=1<<20;out=open(sys.argv[1],"w",encoding="utf8");out.write("mac\tstate\tbytes\twritten\tsha256\tlive bytes\tpath\n")
P={p for p in subprocess.run(["git","--no-optional-locks","ls-files","-z"],cwd=R,capture_output=True).stdout.decode().split("\0") if p.endswith("Cargo.lock")}
for f in glob.glob(L+"own-unsent-texts/*.tsv"):
    for l in open(f,encoding="utf8",errors="replace"):P|={c for c in l.rstrip("\n").split("\t") if c.endswith("/Cargo.lock") and not c.startswith("/") and ".cache/" not in c}
for l in open(L+"g1-m11-walk.jsonl",encoding="utf8"):
    if "Cargo.lock" in l:
        p=json.loads(l)[0]
        if p.endswith("/Cargo.lock"):P.add(p)
P.add("Cargo.lock");print("lock paths known",len(P),flush=True)
def call(m,verb,inp):
    for k in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,verb,"--json","--input="+json.dumps(inp,ensure_ascii=False)],cwd=R,capture_output=True,timeout=150).stdout.decode();return json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]
        except(ValueError,KeyError,OSError,subprocess.TimeoutExpired)as e:print(time.strftime("%T"),m,verb,"no answer",type(e).__name__,flush=True);time.sleep(10*(k+1))
    return {}
for m in sys.argv[2:]:
    D=L+"own-texts-secured/"+m+"/";os.makedirs(D,exist_ok=True,mode=0o700);c=collections.Counter();have={};todo=sorted({os.path.dirname(p) for p in P})
    while todo:
        part=todo[:150];r=call(m,"listing",{"dirs":part})
        if not r:c["folders without answer"]+=len(part);todo=todo[150:];continue
        for x in r.get("rows",[]):
            for e in x.get("entries",[]):
                if e[0]=="Cargo.lock" and e[1]=="f":have[(x["dir"]+"/" if x["dir"] else "")+e[0]]=(e[2],e[3])
        rest=r.get("rest",[]);c["folders cut"]+=len(r.get("truncated",[]));todo=(rest if len(rest)<len(part) else [])+todo[150:];time.sleep(1)
    read=[p for p in sorted(have) if have[p][0]<=MAX]
    def row(p,s,k=""):
        c[s]+=1;out.write("\t".join(map(str,(m,s,have[p][0],time.strftime("%d.%m. %T",time.localtime(have[p][1]/1000)),k,os.path.getsize(R+p) if os.path.isfile(R+p) else "none",p)))+"\n");out.flush()
    for p in have:
        if have[p][0]>MAX:row(p,"too large, other size" if not os.path.isfile(R+p) or os.path.getsize(R+p)!=have[p][0] else "too large, same size as live")
    while read:
        g=[];n=0
        while read and len(g)<20 and n+have[read[0]][0]<2500000:n+=have[read[0]][0];g.append(read.pop(0))
        got={y.get("path"):y for y in call(m,"read",{"paths":g}).get("rows",[])}
        for p in g:
            y=got.get(p) or {}
            if "base64" not in y:row(p,"refused: "+str(y.get("error","no answer"))[:60]);continue
            b=base64.b64decode(y["base64"]);k=hashlib.sha256(b).hexdigest()
            if os.path.isfile(R+p) and open(R+p,"rb").read()==b:c["same as live"]+=1;continue
            if not os.path.exists(D+k):
                open(D+k+".new","wb").write(b);os.replace(D+k+".new",D+k);open(D+k+".path","w",encoding="utf8").write(p+"\n")
            if hashlib.sha256(open(D+k,"rb").read()).hexdigest()!=k:row(p,"SUM WRONG",k);continue
            row(p,"secured",k)
        time.sleep(1)
    print(time.strftime("%T"),m,"locks there",len(have),dict(c),flush=True)
print("END",flush=True)
