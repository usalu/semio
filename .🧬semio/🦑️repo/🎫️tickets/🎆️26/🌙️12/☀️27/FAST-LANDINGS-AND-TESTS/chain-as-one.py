#!/usr/bin/env python3
"""🧵️ chain-as-one.py <new chain stage> <new last stage> <file with sums and paths of step 1> <stage>...: lays two stages. The first holds the outcome of all named stages landed in this order, in one landing, so that no Mac can plan between them. The second holds the files of step 1 with one empty line more, over the outcome of the first, each proven the same program; `-` instead of its name and its list lays only the first. Lands nothing; stops when a base does not fit."""
import ast,hashlib,json,os,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");BUN=os.path.expanduser("~/.local/bin/bun");sha=lambda b:hashlib.sha256(b).hexdigest();rd=lambda p:open(p,"rb").read() if os.path.isfile(p) else None
one,last,listed=sys.argv[1:4];now={};first={};mode={};allowed=[];asked=None;reasons=[]
for s in sys.argv[4:]:
    d=json.load(open(f"{S}{s}/stage.json",encoding="utf8"));tree=f"{S}{s}/tree/"
    if d.get("deletes"):sys.exit("deletes files, not foreseen: "+s)
    for p,h in d["bases"].items():
        old=now[p] if p in now else rd(L+p);first.setdefault(p,None if old is None else sha(old))
        if (None if old is None else sha(old))!=h:sys.exit(f"base does not fit: {s} {p}")
        now[p]=rd(tree+p);mode[p]=os.stat(L+p if os.path.isfile(L+p) else tree+p).st_mode&0o777
    if d.get("ownTextsReason"):reasons.append(s+": "+d["ownTextsReason"])
    allowed+=[x for x in d.get("ownTextsAllowed") or [] if x not in allowed];asked=d.get("ownTextsAskedWorkerReadiness") or asked
def lay(n,files,bases,extra):
    d=S+n+"/"
    if os.path.lexists(d):sys.exit("stands already: "+n)
    for p,b in files.items():os.makedirs(os.path.dirname(d+"tree/"+p),exist_ok=True);open(d+"tree/"+p,"wb").write(b);os.chmod(d+"tree/"+p,mode[p])
    json.dump({"version":1,"id":n.removesuffix("-stage"),"lane":"agent","after":[],"bases":bases,"deletes":[],**extra},open(d+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);subprocess.run([sys.executable,"-I",os.path.dirname(os.path.abspath(__file__))+"/held.py","--hold",n,f"Joined by chain-as-one.py, {__import__('time').strftime('%d %b %H:%M')}: lands only by a GO."],check=True);print(n,len(files),"files, new:",sum(h is None for h in bases.values()))
own={**({"ownTextsReason":" | ".join(reasons)} if reasons else {}),**({"ownTextsAllowed":allowed} if reasons else {}),**({"ownTextsAskedWorkerReadiness":asked} if asked else {})}
lay(one,now,{p:first[p] for p in now},{"title":"The outcome of "+", ".join(x.removesuffix("-stage") for x in sys.argv[4:]),**own})
if last=="-":print("own texts named:",json.dumps(allowed)[:400]);sys.exit(0)
SAME='import {readFileSync} from "node:fs";const t=new Bun.Transpiler({loader:"ts"});const f=JSON.parse(readFileSync(0,"utf8"));console.log(JSON.stringify(f.map(([a,b])=>t.transformSync(a)===t.transformSync(b)&&JSON.stringify(t.scan(a))===JSON.stringify(t.scan(b))&&a.trimEnd()===b.trimEnd())));'
again={};base={};proof={};ts=[]
for l in open(listed,encoding="utf8"):
    p=l.rstrip("\n").partition("  ")[2]
    if not p:continue
    a=now[p] if p in now else rd(L+p);b=a+b"\n";again[p]=b;base[p]=sha(a);mode.setdefault(p,os.stat(L+p).st_mode&0o777)
    if p.endswith(".json"):proof[p]=json.loads(a)==json.loads(b)
    elif p.endswith(".py"):proof[p]=ast.dump(ast.parse(a))==ast.dump(ast.parse(b))
    elif p.endswith(".ts"):ts.append((p,a.decode(),b.decode()))
    else:proof[p]=False
out=json.loads(subprocess.run([BUN,"-e",SAME],input=json.dumps([[a,b] for _,a,b in ts]),capture_output=True,text=True,check=True,timeout=90).stdout);proof.update({p:o for (p,_,_),o in zip(ts,out)})
bad=[p for p,ok in proof.items() if not ok]
if bad:print("NOT PROVEN, left out:",*bad,sep="\n  ")
keep={p:b for p,b in again.items() if p not in bad};lay(last,keep,{p:base[p] for p in keep},{"title":"The files of step 1 once more, last, so that a late Mac applies them first"})
print("own texts named:",json.dumps(allowed)[:400]);print("proven:",len(keep),"| in both:",len(set(now)&set(keep)))
