import json,hashlib,os,sys,shutil
R="/Users/ueli/Documents/semio/"
def atomic(path,data):
    os.makedirs(os.path.dirname(os.path.abspath(path)),exist_ok=True)
    t=path+".rs74tmp";open(t,"wb").write(data);os.replace(t,path)
def put(stage,rel,merged,rebase=True):
    """merged: bytes for the tree; rebase: set base to live bytes."""
    sj=stage+"/stage.json";d=json.load(open(sj))
    assert os.path.realpath(stage+"/tree/"+rel).startswith(os.path.realpath(stage))
    atomic(stage+"/tree/"+rel,merged)
    if rebase:
        lb=open(R+rel,"rb").read();h=hashlib.sha256(lb).hexdigest()
        atomic(stage+"/base/"+h,lb);d["bases"][rel]=h
    atomic(sj,json.dumps(d,ensure_ascii=False,indent=1).encode())
if __name__=="__main__":
    put(sys.argv[1],sys.argv[2],open(sys.argv[3],"rb").read())
