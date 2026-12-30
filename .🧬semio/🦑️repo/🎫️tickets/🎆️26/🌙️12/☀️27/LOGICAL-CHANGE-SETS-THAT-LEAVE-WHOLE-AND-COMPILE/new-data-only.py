"""🆕️ Of the staged unsent work of a machine only what is new and only data, texts, tests, fixtures or notes, and named by no source beside it on live. Copies to <m>-newdata-sorted/tree for overlay-halves.ts. Beside = the file's folder and three folders above, each with its direct children. Usage: python3 -I new-data-only.py <m22>"""
import json,os,re,shutil,sys
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S=json.load(open(L+m+"-work-CHECK-stage/stage.json"))["bases"];new=[p for p,b in S.items() if b is None and not os.path.lexists(R+p)];test=re.compile(r"🧪️|\.test\.|\.spec\.|🧫️");ok=[];why={}
for p in new:
    if p.endswith((".rs",".toml",".lock")):why[p]="Rust or manifest";continue
    if re.search(r"\.(ts|tsx|mts|mjs|js|py)$",p) and not test.search(p):why[p]="source";continue
    ok.append(p)
def beside(p):
    d=os.path.dirname(p);out=[]
    for _ in range(4):
        for a in [d]+[d+"/"+x for x in (os.listdir(R+d) if os.path.isdir(R+d) else []) if os.path.isdir(R+d+"/"+x)]:
            if os.path.isdir(R+a):out+=[a+"/"+x for x in os.listdir(R+a) if x.endswith((".ts",".tsx",".mts",".mjs",".rs",".py"))]
        d=os.path.dirname(d)
    return set(out)
cache={}
def text(f):
    if f not in cache:
        try:cache[f]=open(R+f,encoding="utf8",errors="replace").read()
        except OSError:cache[f]=""
    return cache[f]
keep=[]
for p in ok:
    n=os.path.basename(p);tail=os.path.basename(os.path.dirname(p))+"/"+n if re.fullmatch(r"\W*\.\w+",n) else n;hit=next((f for f in beside(p) if tail in text(f)),None)
    if hit:why[p]="named on live by "+hit[-80:]
    else:keep.append(p)
W=L+m+"-newdata-sorted/";shutil.rmtree(W,ignore_errors=True)
for p in keep:q=W+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);shutil.copyfile(L+m+"-work-CHECK-stage/tree/"+p,q)
print("new",len(new),"data or tests",len(ok),"named by nobody beside",len(keep));import collections;print(collections.Counter(w[:14] for w in why.values()));[print("  named:",p[-80:],"|",w) for p,w in why.items() if w.startswith("named")]
