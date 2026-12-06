import sys,json,hashlib,os
S,P,out=sys.argv[1],sys.argv[2],sys.argv[3]
R="/Users/ueli/Documents/semio/"
assert os.path.realpath(S).startswith("/Users/ueli/semio-wave-sp/")
def aw(path,data):
    t=path+".rs69tmp";open(t,"wb").write(data);os.replace(t,path)
live=open(R+P,"rb").read() if os.path.exists(R+P) else None
d=json.load(open(S+"/stage.json"))
if live is None:
    d["bases"][P]=None
else:
    h=hashlib.sha256(live).hexdigest()
    os.makedirs(S+"/base",exist_ok=True)
    if not os.path.exists(S+"/base/"+h):aw(S+"/base/"+h,live)
    d["bases"][P]=h
if out!="-":
    tp=S+"/tree/"+P;assert os.path.realpath(os.path.dirname(tp)).startswith(S)
    aw(tp,open(out,"rb").read())
aw(S+"/stage.json",(json.dumps(d,indent=1,ensure_ascii=False)+"\n").encode())
print("ok",P[-40:])
