import sys,json,subprocess,os
S,P,out=sys.argv[1],sys.argv[2],sys.argv[3]
R="/Users/ueli/Documents/semio/"
d=json.load(open(S+"/stage.json"));h=d["bases"][P]
t=S+"/tree/"+P;b=S+"/base/"+h;l=R+P
r=subprocess.run(["git","merge-file","-p","-L","stage","-L","base","-L","live",t,b,l],capture_output=True)
open(out,"wb").write(r.stdout);print("conflicts:",r.returncode)
