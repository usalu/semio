import sys,json,subprocess,os,tempfile
R="/Users/ueli/Documents/semio/"
def mf(t,b,l):
    r=subprocess.run(["git","merge-file","-p",t,b,l],capture_output=True);return r.returncode,r.stdout
def run(S,P,pred):
    d=json.load(open(S+"/stage.json"));pd=json.load(open(pred+"/stage.json"))
    if P not in pd["bases"]:print("pred does not touch",P[-50:]);return
    ph=pd["bases"][P]
    live=R+P
    tmp=tempfile.mkdtemp(dir="/Users/ueli/semio-wave-sp/1205/RS69-work")
    c,out=mf(pred+"/tree/"+P,pred+"/base/"+ph,live)
    open(tmp+"/live2","wb").write(out)
    c2,out2=mf(S+"/tree/"+P,S+"/base/"+d["bases"][P],tmp+"/live2")
    print(P[-50:],"pred-on-live conflicts:",c,"stage-on-that conflicts:",c2)
S,pred=sys.argv[1],sys.argv[2]
for P in sys.argv[3:]:run(S,P,pred)
