#!/usr/bin/env python3
"""🧩️ Resolves the token-level conflicts of one item by explicit per-conflict choice and writes the merged file when the live file is unchanged. Usage: N SPEC where SPEC is a JSON object {"1":["l"," ","r"]} (l local side, r remote side, other strings literal) or "r"/"l" for all."""
import json,os,sys,re
O="/tmp/claude-1000/-home-deck-semio/efe55718-9fec-43ec-acef-e8137d998426/scratchpad/m/";WT="/home/deck/semio";T=os.path.dirname(os.path.abspath(__file__))
idx={x[0]:x for x in json.load(open(O+"index.json"))}
n,spec=sys.argv[1],sys.argv[2];_,kind,p,_,_=idx[n]
s=open(O+n+"/wmerged",encoding="utf-8",errors="surrogateescape").read()
sp=json.loads(spec) if spec[0] in "{" else spec
c=[0]
def sub(m):
    c[0]+=1;L,R=m.group(1),m.group(2)
    ch=sp if isinstance(sp,str) else sp[str(c[0])]
    if ch=="l":return L
    if ch=="r":return R
    return "".join(L if x=="l" else R if x=="r" else x for x in ch)
out=re.sub(r"«««LOCAL»»»(.*?)«««REMOTE»»»(.*?)«««END»»»",sub,s,flags=re.S)
fp=os.path.join(WT,p)
cur=open(fp,"rb").read()
if cur!=open(O+n+"/"+("local" if kind=="a3" else "remote"),"rb").read():sys.exit("live changed "+p)
open(fp+".amg14.tmp","wb").write(out.encode("utf-8",errors="surrogateescape"));os.replace(fp+".amg14.tmp",fp)
cf=os.path.join(T,"🗑️generated/afr14-preimages",p+".conflict")
if os.path.exists(cf):os.remove(cf)
open(T+"/🗑️generated/amg14-log.jsonl","a").write(json.dumps({"n":n,"path":p,"spec":sp},ensure_ascii=False)+"\n");print("ok",n,c[0])
