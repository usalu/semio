"""🧱 Checks `--proof-stage`: `up` is the proof stage up to C (clean file merged, A's new file replaced by C's intended add), `before` the one before C (A and B in landing order); each stage.json base equals the live hash, base/ holds the live bytes, tree/ the simulated bytes."""
import hashlib,json,os,sys
H=os.path.dirname(os.path.abspath(__file__));sha=lambda t:hashlib.sha256(t.encode()).hexdigest()
def doc(**ch):
    ls=["line%d"%i for i in range(1,11)]
    for k,v in ch.items():ls[int(k[1:])-1]=v
    return "\n".join(ls)+"\n"
want={"proof-before":{"d/area/f.txt":doc(l2="B"),"d/clean/f.txt":doc(l9="B"),"d/fresh/new.txt":"A new\n","d/clean/t.ts":'import x from "./f.txt";\nconst d="./data/x.json";\nconst m=await import("./lib/m.mjs");const c=require("./lib/c.cjs");\n',"d/clean/data/x.json":"{}\n","d/clean/🐍️/o.py":"print(1)\n","d/clean/🔣️/z.json":"[]\n","d/clean/other/y.txt":"y\n","d/clean/lib/m.mjs":'import "./n.js";\n',"d/clean/lib/n.js":"export {};\n","d/clean/lib/c.cjs":"module.exports={};\n"},
      "proof-up":{"d/area/f.txt":doc(l2="B"),"d/clean/f.txt":doc(l1="C",l9="B"),"d/fresh/new.txt":"C new\n","d/clean/t.ts":'import x from "./f.txt";\nconst d="./data/x.json";\nconst m=await import("./lib/m.mjs");const c=require("./lib/c.cjs");\n',"d/clean/data/x.json":"{}\n","d/clean/🐍️/o.py":"print(1)\n","d/clean/🔣️/z.json":"[]\n","d/clean/other/y.txt":"y\n","d/clean/lib/m.mjs":'import "./n.js";\n',"d/clean/lib/n.js":"export {};\n","d/clean/lib/c.cjs":"module.exports={};\n"}}
live={"d/area/f.txt":doc(),"d/clean/f.txt":doc()}
ok=True
for d,files in want.items():
    s=json.load(open("%s/%s/stage.json"%(H,d)));ok=ok and s["deletes"]==[] and set(s["bases"])==set(files)
    for p,t in files.items():
        ok=ok and open("%s/%s/tree/%s"%(H,d,p)).read()==t
        lh=sha(live[p]) if p in live else None
        ok=ok and s["bases"][p]==lh and (lh is None or open("%s/%s/base/%s"%(H,d,lh)).read()==live[p])
f=json.load(open(H+"/proof-for/stage.json"))
ok=ok and set(f["bases"])=={"d/clean/f.txt","d/clean/t.ts","d/clean/data/x.json","d/clean/🐍️/o.py","d/clean/🔣️/z.json","d/clean/lib/m.mjs","d/clean/lib/n.js","d/clean/lib/c.cjs"} and open(H+"/proof-for/tree/d/clean/f.txt").read()==want["proof-up"]["d/clean/f.txt"] and not os.path.exists(H+"/proof-for/tree/d/area")
print("PROOF PASS" if ok else "PROOF FAIL");sys.exit(0 if ok else 1)
