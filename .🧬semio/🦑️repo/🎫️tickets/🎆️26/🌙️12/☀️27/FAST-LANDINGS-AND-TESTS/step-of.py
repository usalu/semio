#!/usr/bin/env python3
"""🪜 step-of.py <stage> <new name> <title> <path ending>...: lays `<new name>-stage`, one landing step of a finished stage, with exactly the files whose path ends so; bases are those of live now, and a file live has changed against the stage's base is refused, never merged. Files live has already are left out and named."""
import hashlib,json,os,shutil,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
if len(sys.argv)<5:sys.exit(__doc__)
s,n,title,ends=S+sys.argv[1]+"/",sys.argv[2]+"-stage",sys.argv[3],sys.argv[4:];old=json.load(open(s+"stage.json"))["bases"];assert not os.path.exists(S+n),"there already: "+n
take=[]
for e in ends:
    hit=[p for p in old if p.endswith(e)];assert len(hit)==1,(e,len(hit),"files end so");p=hit[0]
    if h(L+p)==h(s+"tree/"+p):print("live already:",p[-80:]);continue
    assert h(L+p)==old[p],"live has moved: "+p
    take.append(p)
for p in take:os.makedirs(os.path.dirname(S+n+"/tree/"+p),exist_ok=True);shutil.copyfile(s+"tree/"+p,S+n+"/tree/"+p)
json.dump(dict(version=1,id=n,lane="agent",title=title,bases={p:old[p] for p in take},deletes=[]),open(S+n+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(n,len(take),"files")
