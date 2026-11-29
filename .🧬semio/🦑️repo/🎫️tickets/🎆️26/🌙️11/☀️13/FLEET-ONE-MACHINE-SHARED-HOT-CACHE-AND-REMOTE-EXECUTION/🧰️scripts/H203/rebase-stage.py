"""H194: three-way rebases the staged files of one stage whose live base moved (git merge-file; clean only) and records the live hash as the new base. usage: rebase-stage.py <stage dir under scratchpad, e.g. H194/s2>"""
import json,hashlib,os,subprocess,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
d=os.path.join(SP,sys.argv[1]);os.chdir(d)
st=json.load(open("stage.json"))
for p,h in list(st["bases"].items()):
    f=os.path.join(ROOT,p)
    if h is None or not os.path.exists(f): continue
    live=open(f,"rb").read();lh=hashlib.sha256(live).hexdigest()
    if lh==h: continue
    ours=os.path.join("tree",p);base=os.path.join("base",h);tmp=ours+".live";open(tmp,"wb").write(live)
    r=subprocess.run(["git","merge-file","-p",ours,base,tmp],capture_output=True);os.remove(tmp)
    print(p[-60:],"conflicts",r.returncode)
    if r.returncode==0:
        open(ours,"wb").write(r.stdout);open(os.path.join("base",lh),"wb").write(live);st["bases"][p]=lh
json.dump(st,open("stage.json","w"),indent=1,ensure_ascii=False)
