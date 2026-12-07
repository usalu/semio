import sys,json,os,shutil,hashlib
# usage: RS81-install.py <stage dir> <tipdir> <repo path>...  : tree := tip content, base := tip content, bases hash updated (keeps .old once)
sd,tip=sys.argv[1:3];paths=sys.argv[3:]
bk='/Users/ueli/semio-wave-sp/1206/RS81/'+sd.rstrip('/').replace('/','_')+'.old'
if not os.path.exists(bk):shutil.copytree(sd,bk,symlinks=True)
d=json.load(open(sd+"/stage.json"));b=json.load(open(tip+"/bases.json"))
for p in paths:
    c=open(tip+"/"+p,"rb").read();h=hashlib.sha256(c).hexdigest()
    assert b[p]==h
    os.makedirs(sd+"/base",exist_ok=True);open(sd+"/base/"+h,"wb").write(c);open(sd+"/tree/"+p,"wb").write(c);d["bases"][p]=h
json.dump(d,open(sd+"/stage.json","w"),ensure_ascii=False,indent=1);print("installed",len(paths))
