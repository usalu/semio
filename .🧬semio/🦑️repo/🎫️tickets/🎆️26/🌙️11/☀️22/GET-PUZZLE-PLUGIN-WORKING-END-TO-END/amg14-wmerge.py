#!/usr/bin/env python3
"""🧩️ Token-level three-way merge (local, base, remote) of every materialized item into <n>/wmerged, with conflict markers kept only where both sides changed the same tokens. Read-only for the worktree."""
import json,re,subprocess,sys,os,tempfile
O="/tmp/claude-1000/-home-deck-semio/efe55718-9fec-43ec-acef-e8137d998426/scratchpad/m/"
idx=json.load(open(O+"index.json"))
tok=lambda s:[json.dumps(t,ensure_ascii=False) for t in re.findall(r"[ \t]+|\n|\w+|[^\w\s]",s)]
res={}
for n,k,p,_,_ in idx:
    if len(sys.argv)>1 and n not in sys.argv[1:]:continue
    rd=lambda f:open(O+n+"/"+f,encoding="utf-8",errors="surrogateescape").read()
    with tempfile.TemporaryDirectory() as td:
        for f in("local","base","remote"):open(td+"/"+f,"w").write("\n".join(tok(rd(f)))+"\n")
        r=subprocess.run(["git","merge-file","-p","-L","local","-L","base","-L","remote",td+"/local",td+"/base",td+"/remote"],capture_output=True,text=True)
    out=[];conf=0;mode=None;buf=[]
    for l in r.stdout.split("\n"):
        if l.startswith("<<<<<<< "):mode="l";conf+=1;out.append("«««LOCAL»»»");continue
        if mode=="l" and l=="=======":mode="r";out.append("«««REMOTE»»»");continue
        if mode=="r" and l.startswith(">>>>>>> "):mode=None;out.append("«««END»»»");continue
        if l=="":continue
        out.append(l if l.startswith("«««") else json.loads(l))
    open(O+n+"/wmerged","w",encoding="utf-8",errors="surrogateescape").write("".join(out))
    res[n]=conf
print(json.dumps(res))
