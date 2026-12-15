import json,hashlib,os,shutil,sys
R="/Users/ueli/Documents/semio/";S="/Volumes/semio-store/v1/blobs/"
rows=json.load(open(sys.argv[1]));done=[]
for r in rows:
    if not r["prevHlc"].endswith("g1-m03"):continue
    p=R+r["path"]
    if not os.path.exists(p) or hashlib.sha256(open(p,"rb").read()).hexdigest()!=r["server"]:continue
    blob=S+r["prev"][:2]+"/"+r["prev"]
    data=open(blob,"rb").read()
    if hashlib.sha256(data).hexdigest()!=r["prev"]:continue
    lost=R+".cache/f/lost/"+r["serverHlc"]+"/"+r["path"]
    os.makedirs(os.path.dirname(lost),exist_ok=True)
    shutil.copy2(p,lost)
    tmp=p+".restore.tmp";open(tmp,"wb").write(data);shutil.copymode(p,tmp);os.replace(tmp,p)
    done.append(r["path"])
open(sys.argv[2],"w").write("\n".join(done)+"\n");print(len(done))
