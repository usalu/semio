"""H228: three-way merges the staged files of one stage over a cumulative chain stage (base = live): usage merge-over.py <cum-stage> <stage> <out-stage>; prints conflicts. Files only one side touches are copied as they are."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
R="/Users/ueli/Documents/semio";cum,stage,out=sys.argv[1:4]
shutil.rmtree(out,ignore_errors=True);shutil.copytree(cum,out)
d=json.load(open(out+"/stage.json",encoding="utf8"));conflicts=[]
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
for dp,_,fs in os.walk(stage+"/tree"):
    for f in fs:
        src=os.path.join(dp,f);rel=os.path.relpath(src,stage+"/tree");dst=out+"/tree/"+rel
        if not os.path.exists(dst):
            os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copy(src,dst);d["bases"][rel]=sha(R+"/"+rel);continue
        r=subprocess.run(["git","merge-file","-p",dst,R+"/"+rel,src],capture_output=True)
        if r.returncode>0:conflicts.append((rel,r.returncode))
        open(dst,"wb").write(r.stdout)
d["title"]=d["title"]+" + merged stage"
json.dump(d,open(out+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print("conflicts:",[(c[0].split("library/")[-1],c[1]) for c in conflicts])
