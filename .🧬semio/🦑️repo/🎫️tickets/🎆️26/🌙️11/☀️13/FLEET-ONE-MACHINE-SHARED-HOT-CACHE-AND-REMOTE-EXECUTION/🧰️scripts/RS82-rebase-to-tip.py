import sys,os,json,hashlib,shutil
stage,tip=sys.argv[1],sys.argv[2];files=sys.argv[3:]
d=json.load(open(stage+"/stage.json"));bj=json.load(open(tip+"/bases.json"))
for p in files or list(bj):
    f=tip+"/"+p
    if not os.path.exists(f):print("no tip content",p);continue
    b=open(f,"rb").read();h=hashlib.sha256(b).hexdigest()
    assert bj[p]==h,(p,bj[p],h)
    os.makedirs(stage+"/base",exist_ok=True);open(stage+"/base/"+h,"wb").write(b);d["bases"][p]=h;print("base set",p[-60:],h[:8])
json.dump(d,open(stage+"/stage.json","w"),ensure_ascii=False,indent=1)
