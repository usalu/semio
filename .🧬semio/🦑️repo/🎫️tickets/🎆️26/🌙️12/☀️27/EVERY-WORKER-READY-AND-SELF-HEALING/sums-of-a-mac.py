"""🧮️ Compares the texts of a Mac with live by their SUMS, so that a file of equal size with another text is seen (a look by sizes does not see it). Asks the Mac only for sums, through the mesh, and hashes live here. Reads only. Input: a JSON list whose rows begin with the path and the bytes. Writes one row per file whose sum differs: path, bytes, the Mac's sum, live's sum. Usage: sums-of-a-mac.py <g1-m14> <list.json> <out.tsv> [<name pattern>]"""
import concurrent.futures as c,hashlib,json,re,subprocess,sys,time
m,src,out=sys.argv[1:4];pat=re.compile(sys.argv[4]) if len(sys.argv)>4 else None;L="/Users/ueli/Documents/semio/"
W=[(x[0],x[1]) for x in json.load(open(src)) if pat is None or pat.search(x[0])];t0=time.time()
def ask(paths):
    for k in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--language=en","--input=-"],input=json.dumps({"paths":paths,"digests":True},ensure_ascii=False).encode(),capture_output=True,timeout=180,cwd=L).stdout.decode();return json.JSONDecoder().raw_decode(q[q.find("{"):])[0]["result"]
        except(ValueError,KeyError,subprocess.TimeoutExpired):time.sleep(2)
    return None
def sha(p):
    try:return hashlib.sha256(open(L+p,"rb").read()).hexdigest()
    except OSError:return None
def batch(part):
    got={};todo=list(part)
    while todo:
        r=ask(todo)
        if r is None or not r["rows"]:break
        for x in r["rows"]:got[x["path"]]=x.get("sha256") or "error "+str(x.get("error"))
        n=r.get("rest") or []
        if len(n)>=len(todo):break
        todo=n
    return [(p,got.get(p,"no answer"),sha(p)) for p in part]
step=200;P=[[w[0] for w in W[i:i+step]] for i in range(0,len(W),step)];B=dict(W);same=bad=0;f=open(out,"w",encoding="utf8")
with c.ThreadPoolExecutor(3) as e:
    for i,rows in enumerate(e.map(batch,P)):
        for p,a,b in rows:
            if a==b:same+=1
            elif len(a)==64:f.write(f"{p}\t{B[p]}\t{a}\t{b}\n");bad+=1
            else:f.write(f"{p}\t{B[p]}\t{a}\t{b}\n");bad+=1
        f.flush()
        if i%50==0:print(time.strftime("%T"),(i+1)*step,"of",len(W),"same",same,"other",bad,round(time.time()-t0),"s",flush=True)
print(time.strftime("%T"),m,"through: same",same,"other or no answer",bad,round(time.time()-t0),"s")
