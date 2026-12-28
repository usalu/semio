import json,os,hashlib,shutil
h=os.path.expanduser("~/.local/share/semio/");S=h+"cargo-need-stage"
O="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation"
import sys
# check overlay: live + 5a8 + batch 7 + this stage
C=h+sys.argv[1];shutil.rmtree(C,ignore_errors=True);os.makedirs(C+"/tree")
import subprocess,tempfile
R="/Users/ueli/Documents/semio/"
def read(p): return open(p,"rb").read() if os.path.isfile(p) else None
cur={}
for stage in ["5a8-1-stage","common-batch-7-stage"]:
    sm=json.load(open(h+stage+"/stage.json"))
    for root,_,fs in os.walk(h+stage+"/tree"):
        for f in fs:
            p=os.path.relpath(os.path.join(root,f),h+stage+"/tree")
            if f==".DS_Store" or f.startswith("Cargo.") or f.endswith(".rs"): continue
            theirs=read(os.path.join(root,f));ours=cur.get(p,read(R+p))
            b=sm["bases"].get(p)
            if ours is not None and ours!=theirs and b and hashlib.sha256(ours).hexdigest()!=b:
                base=read(h+stage+"/base/"+p) or read(h+stage+"/base/"+b)
                if base is None: print("no base",stage,p)
                else:
                    with tempfile.TemporaryDirectory() as d:
                        n=[d+"/o",d+"/b",d+"/t"]
                        for x,y in zip(n,(ours,base,theirs)): open(x,"wb").write(y)
                        r=subprocess.run(["git","merge-file","-p",*n],capture_output=True)
                        if r.returncode: print("conflict (batch version taken)",stage,p[-90:])
                        else: theirs=r.stdout
            cur[p]=theirs
if len(sys.argv)>2:
    sm=json.load(open(S+"/stage.json"))
    for root,_,fs in os.walk(S+"/tree"):
        for f in fs:
            p=os.path.relpath(os.path.join(root,f),S+"/tree");theirs=read(os.path.join(root,f));ours=cur.get(p,read(R+p));b=sm["bases"][p]
            if theirs==read(S+"/base/"+b): continue
            if hashlib.sha256(ours).hexdigest()!=b:
                with tempfile.TemporaryDirectory() as d:
                    n=[d+"/o",d+"/b",d+"/t"]
                    for x,y in zip(n,(ours,read(S+"/base/"+b),theirs)): open(x,"wb").write(y)
                    r=subprocess.run(["git","merge-file","-p",*n],capture_output=True)
                    if r.returncode: sys.exit("conflict of my stage "+p)
                    theirs=r.stdout
            cur[p]=theirs
json.dump({"version":1,"id":sys.argv[1],"lane":"agent","title":"check overlay","bases":{},"deletes":[]},open(C+"/stage.json","w"))
for p,data in cur.items():
    if data!=read(R+p):
        os.makedirs(os.path.dirname(C+"/tree/"+p),exist_ok=True);open(C+"/tree/"+p,"wb").write(data)

