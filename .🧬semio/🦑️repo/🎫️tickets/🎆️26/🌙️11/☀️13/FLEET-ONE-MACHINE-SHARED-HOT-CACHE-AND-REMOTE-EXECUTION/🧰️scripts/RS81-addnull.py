import sys,json,os,shutil,subprocess
# usage: RS81-addnull.py <id> : files whose stage base is non-null but the simulated predecessor state has no such file => the stage ADDs them (base null). Backs up once.
sid=sys.argv[1];S=[l.split()[1] for l in open("queue.txt",encoding="utf8") if l.split() and l.split()[0]==sid][0]
tip="../../🗑️generated/RS81/tip-"+sid;subprocess.run(["rm","-rf",tip]);subprocess.run(["python3","../precheck/conflicts.py","queue.txt","--tip",sid,"--out",tip],capture_output=True)
b=json.load(open(tip+"/bases.json"));d=json.load(open(S+"/stage.json"));n=0
bk='/Users/ueli/semio-wave-sp/1206/RS81/'+S.rstrip('/').replace('/','_')+'.old'
if not os.path.exists(bk):shutil.copytree(S,bk,symlinks=True)
for p,h in d["bases"].items():
    if h is not None and b.get(p,"x") is None and os.path.exists(S+"/tree/"+p):d["bases"][p]=None;n+=1;print("add",p[-80:])
json.dump(d,open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print(n)
