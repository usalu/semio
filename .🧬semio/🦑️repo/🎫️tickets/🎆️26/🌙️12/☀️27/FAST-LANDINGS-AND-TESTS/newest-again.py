#!/usr/bin/env python3
"""🌱️ newest-again.py <new stage name> <landed step-1 stage>...: lays a stage that holds the new files of landed steps once more, each with one empty line more at its end, so that it is a real new version and the newest on the way. Proof for every file that it is the same program: JSON to the same value, Python to the same tree, TypeScript to the same output of the transpiler and the same tokens. Lands nothing. Refuses a file that has changed on live since, or of a kind it cannot prove."""
import ast,hashlib,json,os,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");BUN=os.path.expanduser("~/.local/bin/bun");sha=lambda b:hashlib.sha256(b).hexdigest()
SAME='import {readFileSync} from "node:fs";const t=new Bun.Transpiler({loader:"ts"});const f=JSON.parse(readFileSync(0,"utf8"));console.log(JSON.stringify(f.map(([a,b])=>t.transformSync(a)===t.transformSync(b)&&JSON.stringify(t.scan(a))===JSON.stringify(t.scan(b))&&a.trimEnd()===b.trimEnd())));'
name=sys.argv[1].removesuffix("-stage")+"-stage";bases={};ts=[];proof={}
def named(s):
    """📜️ The files a landed stage brought, with their sums; `@file` names a list of sums and paths instead."""
    if s[0]=="@":return [tuple(l.rstrip("\n").split("  ",1)) for l in open(s[1:],encoding="utf8") if l.strip()]
    return [(sha(open(S+s+"/tree/"+p,"rb").read()),p) for p in json.load(open(S+s+"/stage.json",encoding="utf8"))["bases"]]
for s in sys.argv[2:]:
    for h,p in named(s):
        a=open(L+p,"rb").read()
        if sha(a)!=h:sys.exit("changed on live since: "+p)
        b=a+b"\n";bases[p]=(sha(a),b)
        if p.endswith(".json"):proof[p]=json.loads(a)==json.loads(b)
        elif p.endswith(".py"):proof[p]=ast.dump(ast.parse(a))==ast.dump(ast.parse(b))
        elif p.endswith(".ts"):ts.append((p,a.decode(),b.decode()))
        else:sys.exit("no proof for this kind: "+p)
out=json.loads(subprocess.run([BUN,"-e",SAME],input=json.dumps([[a,b] for _,a,b in ts]),capture_output=True,text=True,check=True,timeout=90).stdout);proof.update({p:o for (p,_,_),o in zip(ts,out)})
bad=[p for p,ok in proof.items() if not ok]
if bad or len(proof)!=len(bases):sys.exit("not the same program: "+", ".join(bad))
if os.path.lexists(S+name):sys.exit("stands already: "+name)
for p,(h,b) in bases.items():
    os.makedirs(os.path.dirname(f"{S}{name}/tree/{p}"),exist_ok=True);open(f"{S}{name}/tree/{p}","wb").write(b);os.chmod(f"{S}{name}/tree/{p}",os.stat(L+p).st_mode&0o777)
json.dump({"version":1,"id":name.removesuffix("-stage"),"lane":"agent","title":"The new files of landed first steps once more, with one empty line more, so that slow machines receive them first","after":[],"bases":{p:h for p,(h,_) in bases.items()},"deletes":[]},open(S+name+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print(len(bases),"files, all proven the same program:",sum(p.endswith(".json") for p in bases),"JSON,",sum(p.endswith(".py") for p in bases),"Python,",len(ts),"TypeScript")
