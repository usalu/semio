"""🗺️ What one machine holds in one folder that live does not have like that: walks the folder there with the mesh verb `listing` (names, sizes, times; no contents), then asks the checksums (`read`) of the files that differ in size, are missing on live, or were written there after <since> although no arrival explains it. Prints path, time and kind (new, differs); reads only. --limit=<minutes> bounds the walk (default 15), --secure copies the text of each into own-texts-secured/<machine>/ with its path beside it. Usage: python3 -I area-on-machine.py [--limit=N] [--secure] <g1-m11> <folder below the repo> <since dd.mm HH:MM> <out.json>"""
import json,os,subprocess,sys,time,hashlib
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
LIMIT=next((float(a[8:])*60 for a in sys.argv if a.startswith("--limit=")),900);SECURE="--secure" in sys.argv;A=[a for a in sys.argv[1:] if not a.startswith("--")];m,top,since,out=A[:4];L=T.split(".🧬semio/")[0];SINCE=time.mktime(time.strptime("2026."+since,"%Y.%d.%m %H:%M"));SKIP={"target","node_modules",".cache","🗑️generated"};todo=[top.rstrip("/")];found=[];dirs=0;t0=time.time()
while todo and time.time()-t0<LIMIT:
    part,todo=todo[:40],todo[40:]
    q=subprocess.run([M.REPO,"fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":part},ensure_ascii=False)],capture_output=True,text=True,timeout=120).stdout
    R=json.loads(q[q.index("{"):])["result"];todo+=R.get("rest") or []
    for r in R["rows"]:
        dirs+=1
        for n,k,size,ms in r.get("entries") or []:
            p=r["dir"]+"/"+n
            if k=="d":
                if n not in SKIP:todo.append(p)
            elif k=="f":
                try:st=os.stat(L+p).st_size
                except OSError:st=None
                if st is None or st!=size or ms/1000>=SINCE:found.append((p,size,ms,st))
print(time.strftime("%T"),"folders",dirs,"left",len(todo),"candidates",len(found),flush=True)
rows=M.read(m,[f[0] for f in found],120) or {};keep=[]
for p,size,ms,st in found:
    h=rows.get(p,{}).get("sha256")
    if h is None or st is None or h!=hashlib.sha256(open(L+p,"rb").read()).hexdigest():keep.append({"path":p,"sha256":h,"bytes":size,"mtimeMs":ms,"kind":"new" if st is None else "differs"})
if SECURE:
    import base64
    O=os.path.expanduser("~/.local/share/semio/own-texts-secured/"+m+"/");os.makedirs(O,exist_ok=True,mode=0o700);done=0
    for x in keep:
        b=(rows.get(x["path"]) or {}).get("base64")
        if b is None or x["sha256"] is None:continue
        b=base64.b64decode(b)
        if hashlib.sha256(b).hexdigest()!=x["sha256"]:continue
        if not os.path.exists(O+x["sha256"]):open(O+x["sha256"],"wb").write(b)
        open(O+x["sha256"]+".path","w",encoding="utf8").write(x["path"]);x["secured"]=True;done+=1
    print(time.strftime("%T"),"secured",done,"of",len(keep),"not",[x["path"][-60:] for x in keep if not x.get("secured")][:6],flush=True)
json.dump(keep,open(out,"w",encoding="utf8"),ensure_ascii=False,indent=0);print(time.strftime("%T"),len(keep),"differ from live or are new",flush=True)
for x in sorted(keep,key=lambda x:x["mtimeMs"])[-14:]:print(time.strftime("%d %H:%M",time.localtime(x["mtimeMs"]/1000)),x["kind"],x["path"][len(top):][-110:])
