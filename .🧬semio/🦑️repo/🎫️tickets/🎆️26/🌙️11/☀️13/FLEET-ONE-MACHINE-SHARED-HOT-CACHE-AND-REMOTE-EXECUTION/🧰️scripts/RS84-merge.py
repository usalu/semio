import sys,os,json,hashlib,shutil,subprocess,tempfile
# usage: RS84-merge.py <stage> <tipdir> <repo path> <basefile> : 3-way merge stage tree (theirs) onto tip (ours) from basefile; installs on success, else writes <path>.conflict next to scratch and prints
S,tip,p,bf=sys.argv[1:5]
bk='/Users/ueli/semio-wave-sp/1206/RS84/'+S.rstrip('/').replace('/','_')+'.old'
if not os.path.exists(bk):shutil.copytree(S,bk,symlinks=True)
c=open(tip+"/"+p,"rb").read();h=hashlib.sha256(c).hexdigest()
with tempfile.TemporaryDirectory() as t:
    crlf=b"\r\n" in c
    for n,f in(("t",S+"/tree/"+p),("b",bf),("o",tip+"/"+p)):
        x=open(f,"rb").read().replace(b"\r\n",b"\n");open(t+"/"+n,"wb").write(x)
    r=subprocess.run(["git","merge-file","-p","--diff3","-L","stage","-L","base","-L","cur",t+"/t",t+"/b",t+"/o"],capture_output=True)
G="../../🗑️generated/RS84/m/";os.makedirs(G,exist_ok=True);tag=hashlib.md5((S+p).encode()).hexdigest()[:8]
if crlf:r.stdout=r.stdout.replace(b"\r\n",b"\n").replace(b"\n",b"\r\n")
if r.returncode==0:
    open(S+"/tree/"+p,"wb").write(r.stdout);os.makedirs(S+"/base",exist_ok=True);open(S+"/base/"+h,"wb").write(c)
    d=json.load(open(S+"/stage.json"));d["bases"][p]=h;json.dump(d,open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print("merged clean",p[-60:])
else:
    open(G+tag+".conflict","wb").write(r.stdout);open(G+tag+".path","w").write(S+"\n"+p+"\n"+tip+"\n"+h);print("CONFLICT",G+tag+".conflict",r.returncode)
