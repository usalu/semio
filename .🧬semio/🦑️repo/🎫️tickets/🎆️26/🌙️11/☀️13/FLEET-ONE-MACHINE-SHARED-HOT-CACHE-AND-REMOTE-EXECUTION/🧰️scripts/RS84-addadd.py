import sys,os,json,hashlib,shutil
# usage: RS84-addadd.py <stage dir> <tipdir> [paths..]: files the stage adds (base null) that exist in the tip become modifications on top of the tip content (use only when the tip content is the earlier stage's version of the same file and the stage tree extends it)
S,tip=sys.argv[1:3];only=sys.argv[3:]
bk='/Users/ueli/semio-wave-sp/1206/RS84/'+S.rstrip('/').replace('/','_')+'.old'
if not os.path.exists(bk):shutil.copytree(S,bk,symlinks=True)
d=json.load(open(S+"/stage.json"));bj=json.load(open(tip+"/bases.json"))
for p,h in list(d["bases"].items()):
    if h is not None or (only and p not in only):continue
    c=tip+"/"+p
    if not os.path.exists(c):continue
    b=open(c,"rb").read();x=hashlib.sha256(b).hexdigest();assert bj[p]==x
    os.makedirs(S+"/base",exist_ok=True);open(S+"/base/"+x,"wb").write(b);d["bases"][p]=x;print("add-add -> modify",p[-70:])
json.dump(d,open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
