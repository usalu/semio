#!/usr/bin/env python3
"""🧩️ Resolves the line-level diff3 hunks of one materialized item by explicit decision per hunk and writes the merged file when the live file is unchanged. Decisions: l local, r remote, b local then remote, B remote then local, x base, t token-level merge of that hunk (falls back to remote where tokens collide), or a JSON list of literals with "l","r","b" as side references. Usage: N SPEC where SPEC is `all=r` or `1=r,2=t,3=l`; --text N prints hunks."""
import json,os,sys,re,subprocess,tempfile
O="/tmp/claude-1000/-home-deck-semio/efe55718-9fec-43ec-acef-e8137d998426/scratchpad/m/";WT="/home/deck/semio";T=os.path.dirname(os.path.abspath(__file__))
idx={x[0]:x for x in json.load(open(O+"index.json"))}
def toks(s):return [json.dumps(t,ensure_ascii=False) for t in re.findall(r"[ \t]+|\n|\w+|[^\w\s]",s)]
def tmerge(L,B,R):
    with tempfile.TemporaryDirectory() as td:
        for f,v in(("l",L),("b",B),("r",R)):open(td+"/"+f,"w").write("\n".join(toks(v))+"\n")
        r=subprocess.run(["git","merge-file","-p",td+"/l",td+"/b",td+"/r"],capture_output=True,text=True)
    if r.returncode!=0:return None
    return "".join(json.loads(x) for x in r.stdout.split("\n") if x)
n,spec=sys.argv[1],sys.argv[2];_,kind,p,_,_=idx[n]
rd=lambda f:open(O+n+"/"+f,"rb").read()
fp=os.path.join(WT,p)
if open(fp,"rb").read()!=rd("local" if kind=="a3" else "remote"):sys.exit("live changed "+p)
dec={};dflt=None
if spec.startswith("all="):dflt=spec[4:]
else:
    for kv in re.split(r",(?=\d+=)",spec):k,v=kv.split("=",1);dec[int(k)]=v
lines=rd("diff3").decode("utf-8","surrogateescape").split("\n");out=[];h=0;mode=None;buf={}
for ln in lines:
    if mode is None and ln.startswith("<<<<<<< "):mode="l";h+=1;buf={"l":[],"b":[],"r":[]};continue
    if mode=="l" and ln.startswith("||||||| "):mode="b";continue
    if mode=="b" and ln=="=======":mode="r";continue
    if mode=="r" and ln.startswith(">>>>>>> "):
        d=dec.get(h,dflt);L,B,R=buf["l"],buf["b"],buf["r"]
        if d is None:sys.exit(f"no decision for hunk {h}")
        if d=="t":
            m=tmerge("\n".join(L)+"\n","\n".join(B)+"\n","\n".join(R)+"\n")
            out+=(m.rstrip("\n").split("\n") if m is not None else R)
            if m is None:print("hunk",h,"token collision, took remote")
        elif d.startswith("["):
            for x in json.loads(d):
                if re.fullmatch(r"[lrb]\[-?\d*:-?\d*\]",x):
                    a,b=x[2:-1].split(":");out+={"l":L,"r":R,"b":B}[x[0]][int(a) if a else None:int(b) if b else None]
                else:out+=(L if x=="l" else R if x=="r" else B if x=="b" else [x])
        else:out+={"l":L,"r":R,"b":L+R,"B":R+L,"x":B}[d]
        mode=None;continue
    if mode:buf[mode].append(ln)
    else:out.append(ln)
res="\n".join(out).encode("utf-8","surrogateescape")
open(fp+".amg14.tmp","wb").write(res);os.replace(fp+".amg14.tmp",fp)
cf=os.path.join(T,"🗑️generated/afr14-preimages",p+".conflict")
if os.path.exists(cf):os.remove(cf)
open(T+"/🗑️generated/amg14-log.jsonl","a").write(json.dumps({"n":n,"path":p,"spec":spec},ensure_ascii=False)+"\n");print("ok",n,h)
