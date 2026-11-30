import hashlib,json,os,shutil,sys
stage,path=sys.argv[1],sys.argv[2]
s=json.load(open(stage+"/stage.json"))
target=stage+"/tree/"+path
if path not in s["bases"] and not os.path.exists(target):
    data=open(path,"rb").read();h=hashlib.sha256(data).hexdigest()
    s["bases"][path]=h;open(stage+"/base/"+h,"wb").write(data)
    os.makedirs(os.path.dirname(target),exist_ok=True);shutil.copy(path,target)
    json.dump(s,open(stage+"/stage.json","w"),indent=1,ensure_ascii=False)
print("staged",path[-50:])
