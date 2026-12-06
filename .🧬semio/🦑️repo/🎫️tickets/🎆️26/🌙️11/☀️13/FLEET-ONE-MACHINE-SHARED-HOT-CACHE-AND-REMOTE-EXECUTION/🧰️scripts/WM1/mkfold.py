"""🧬 WM1: the chain base of a path = live with every closure stage that touches it applied in landing order by a three-way merge (git merge-file, then the refined merge when git conflicts). Only paths in CHAIN are folded; the others take live. usage: mkfold.py <fold-dir> <order.json> <queue.txt>"""
import hashlib,json,os,subprocess,sys,tempfile
sys.path.insert(0,"/Users/ueli/semio-wave-sp/1205/WM1");import oracle
R="/Users/ueli/Documents/semio/";fold,order,queue=sys.argv[1:4]
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/"
chain=[P+x for x in ("🧺️batch/🟦️.ts","🧬️schema/🔣️.json","📖️texts/🔣️.json")]
live=[P+x for x in ("🟦️.ts","🧭️flow/🟦️.ts","🧪️tests/🟦️.ts","🧪️tests/🌊️drift/🟦️.ts")]
by={l.split()[0]:l.split() for l in open(queue) if l.strip()}
order=json.load(open(order));sha=lambda b:hashlib.sha256(b).hexdigest();tmp=tempfile.mkdtemp();bases={}
def git(o,b,t):
    fs=[]
    for n,x in (("o",o),("b",b),("t",t)):
        open(tmp+"/"+n,"wb").write(x);fs.append(tmp+"/"+n)
    r=subprocess.run(["git","merge-file","-p"]+fs,capture_output=True);return r.stdout if r.returncode==0 else None
for p in chain+live:
    cur=open(R+p,"rb").read()
    for s in (order if p in chain else []):
        tp=by[s][1]+"/tree/"+p
        if not os.path.exists(tp):continue
        d=json.load(open(by[s][1]+"/stage.json"));h=d["bases"].get(p);tree=open(tp,"rb").read()
        if h is None or h==sha(cur):cur=tree;continue
        base=open(by[s][1]+"/base/"+h,"rb").read();new=git(tree,base,cur)
        if new is None:new=oracle.merge_refined(base,tree,cur)[1]
        assert new is not None,("chain conflict",s,p)
        cur=new
    os.makedirs(os.path.dirname(fold+"/"+p),exist_ok=True);open(fold+"/"+p,"wb").write(cur);bases[p]=sha(cur)
json.dump(bases,open(fold+"/bases.json","w"),ensure_ascii=False,indent=1)
print({k.split("land/")[1]:v[:10] for k,v in bases.items()})
