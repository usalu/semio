import sys,json,hashlib,subprocess,os,tempfile
S,P=sys.argv[1],sys.argv[2]
R="/Users/ueli/Documents/semio/"
d=json.load(open(S+"/stage.json"));h=d["bases"][P]
t=S+"/tree/"+P;b=S+"/base/"+h;l=R+P
print("base sha",h,"live sha",hashlib.sha256(open(l,"rb").read()).hexdigest())
print("== stage vs base (intent) ==");print(subprocess.run(["diff","-u",b,t],capture_output=True,text=True).stdout[:int(sys.argv[3]) if len(sys.argv)>3 else 6000])
print("== base vs live ==");print(subprocess.run(["diff","-u",b,l],capture_output=True,text=True).stdout[:int(sys.argv[3]) if len(sys.argv)>3 else 6000])
