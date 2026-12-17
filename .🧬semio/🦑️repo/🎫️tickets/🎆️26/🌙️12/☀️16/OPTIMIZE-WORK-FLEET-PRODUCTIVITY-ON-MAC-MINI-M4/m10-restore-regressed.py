import json,os,sys,hashlib,collections
R="/Users/ueli/Documents/semio/";B="/Users/Shared/semio-store/v1/blobs/";here=os.path.dirname(os.path.abspath(__file__))
apply=sys.argv[1:2]==["apply"];t=collections.Counter()
def sha(p):
    try:return hashlib.sha256(open(p,"rb").read()).hexdigest()
    except:return None
for x in json.load(open(here+"/🗑️generated/regress.json")):
    p=R+x["path"]
    if x["headby"]=="g1-server": t["skip-server-head"]+=1;continue
    if x["path"].endswith(".lock") or sha(p)!=x["cur"]: t["skip-moved-or-lock"]+=1;continue
    data=open(B+x["m10"][:2]+"/"+x["m10"],"rb").read()
    if hashlib.sha256(data).hexdigest()!=x["m10"]: t["bad-blob"]+=1;continue
    if apply:
        tmp=p+".m10-restore";open(tmp,"wb").write(data)
        if sha(p)!=x["cur"]: os.remove(tmp);t["moved-meanwhile"]+=1;continue
        os.replace(tmp,p);t["restored"]+=1
    else: t["would-restore"]+=1
print(dict(t))
