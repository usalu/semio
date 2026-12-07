"""🧪 Builds the three synthetic stages A (edits area, adds fresh), B (edits area: conflicts with A; edits clean), C (edits clean: merges with B; adds fresh: add/add with A) over a live that equals every base."""
import json,hashlib,os,shutil
H=os.path.dirname(os.path.abspath(__file__))
sha=lambda t:hashlib.sha256(t.encode()).hexdigest()
def doc(**ch):
    ls=["line%d"%i for i in range(1,11)]
    for k,v in ch.items():ls[int(k[1:])-1]=v
    return "\n".join(ls)+"\n"
def put(f,t):
    os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"w").write(t)
orig=doc()
live={"d/area/f.txt":orig,"d/clean/f.txt":orig}
stages={"A":{"d/area/f.txt":doc(l2="A"),"d/fresh/new.txt":"A new\n"},
        "B":{"d/area/f.txt":doc(l2="B"),"d/clean/f.txt":doc(l9="B"),"d/clean/t.ts":'import x from "./f.txt";\nconst d="./data/x.json";\nconst m=await import("./lib/m.mjs");const c=require("./lib/c.cjs");\n',"d/clean/data/x.json":"{}\n","d/clean/🐍️/o.py":"print(1)\n","d/clean/🔣️/z.json":"[]\n","d/clean/other/y.txt":"y\n"},
        "C":{"d/clean/f.txt":doc(l1="C"),"d/fresh/new.txt":"C new\n"}}
extra={"A":{"d/clean/lib/m.mjs":'import "./n.js";\n',"d/clean/lib/n.js":"export {};\n","d/clean/lib/c.cjs":"module.exports={};\n"}}
for d in("A","B","C","live"):shutil.rmtree(H+"/"+d,ignore_errors=True)
for p,t in live.items():put("%s/live/%s"%(H,p),t)
for st,files in stages.items():
    bases={}
    for p,t in files.items():
        b=live.get(p);bases[p]=sha(b) if b is not None else None
        if b is not None:put("%s/%s/base/%s"%(H,st,sha(b)),b)
        put("%s/%s/tree/%s"%(H,st,p),t)
    for p,t in extra.get(st,{}).items():put("%s/%s/tree/%s"%(H,st,p),t)
    put("%s/%s/stage.json"%(H,st),json.dumps({"version":1,"id":st,"bases":bases},indent=1))
