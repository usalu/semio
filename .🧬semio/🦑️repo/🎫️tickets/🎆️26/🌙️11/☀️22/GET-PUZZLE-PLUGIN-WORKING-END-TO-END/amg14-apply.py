#!/usr/bin/env python3
"""🧩️ Writes the token-level three-way merge of one reviewed item (no conflict markers) to its worktree path, only when the live file still equals the side it was materialized from. Usage: N..."""
import json,os,sys
O="/tmp/claude-1000/-home-deck-semio/efe55718-9fec-43ec-acef-e8137d998426/scratchpad/m/";WT="/home/deck/semio";T=os.path.dirname(os.path.abspath(__file__))
idx={x[0]:x for x in json.load(open(O+"index.json"))}
for n in sys.argv[1:]:
    _,kind,p,_,_=idx[n];rd=lambda f:open(O+n+"/"+f,"rb").read()
    m=rd("wmerged")
    if b"\xc2\xab\xc2\xab\xc2\xabLOCAL" in m:print("conflict",n);continue
    fp=os.path.join(WT,p)
    if open(fp,"rb").read()!=rd("local" if kind=="a3" else "remote"):print("live changed",n);continue
    open(fp+".amg14.tmp","wb").write(m);os.replace(fp+".amg14.tmp",fp)
    c=os.path.join(T,"🗑️generated/afr14-preimages",p+".conflict")
    if os.path.exists(c):os.remove(c)
    open(T+"/🗑️generated/amg14-log.jsonl","a").write(json.dumps({"n":n,"path":p,"how":"token-merge"},ensure_ascii=False)+"\n");print("ok",n)
