import json,hashlib,os,sys,subprocess
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","precheck"))
import refined_merge,put
sha=lambda b:hashlib.sha256(b).hexdigest()
SC="/private/tmp/claude-501/s/902427496559/scratchpad/"
def rebase(stage,rel,newbase_file,out=None):
    d=json.load(open(stage+"/stage.json"));h=d["bases"][rel]
    tb=open(stage+"/tree/"+rel,"rb").read();nb=open(newbase_file,"rb").read()
    ob=open(stage+"/base/"+h,"rb").read() if h else None
    if ob is None:raise SystemExit("no old base")
    if sha(nb)==h:print("already");return True
    o,m,_,_=refined_merge.merge_refined(ob,tb,nb)
    print(o,rel[-60:])
    if m is None:
        r=subprocess.run(["git","merge-file","-p","-L","stage","-L","oldbase","-L","newbase",stage+"/tree/"+rel,stage+"/base/"+h,newbase_file],capture_output=True)
        open(out or SC+"rs71-conflict.txt","wb").write(r.stdout);return False
    put.atomic(stage+"/tree/"+rel,m)
    put.atomic(stage+"/base/"+sha(nb),nb);d["bases"][rel]=sha(nb)
    put.atomic(stage+"/stage.json",json.dumps(d,ensure_ascii=False,indent=1).encode())
    return True
if __name__=="__main__":
    rebase(sys.argv[1],sys.argv[2],sys.argv[3],sys.argv[4] if len(sys.argv)>4 else None)
