import hashlib,json,os,sys
stage=sys.argv[1] if len(sys.argv)>1 else "/Users/ueli/semio-wave-sp/1207/AP2/a"
root=os.environ.get("REPO_ROOT","/Users/ueli/Documents/semio")
doc=json.load(open(os.path.join(stage,"stage.json")))
rows=[]
for path,base in doc["bases"].items():
    live=os.path.join(root,path);new=os.path.join(stage,"tree",path)
    have=hashlib.sha256(open(live,"rb").read()).hexdigest() if os.path.exists(live) else None
    if have!=base:print("STALE",path);sys.exit(2)
    rows.append((live,new))
if "--apply" not in sys.argv:print("dry run ok:",len(rows),"files");sys.exit(0)
for live,new in rows:
    os.makedirs(os.path.dirname(live),exist_ok=True)
    tmp=live+".ap4.tmp"
    open(tmp,"wb").write(open(new,"rb").read());os.replace(tmp,live)
    print("wrote",live[-60:])
