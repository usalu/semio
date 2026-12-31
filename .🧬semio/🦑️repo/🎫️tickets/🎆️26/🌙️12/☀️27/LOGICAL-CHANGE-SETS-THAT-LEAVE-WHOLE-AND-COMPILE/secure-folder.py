"""🛟️ Secures every file of a folder on one machine that differs from live, and prints sum, time and whether live has the path. Reads the machine only. Usage: python3 -I secure-folder.py <machine> <folder>"""
import base64,hashlib,json,os,subprocess,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
m,root=sys.argv[1],sys.argv[2].rstrip("/");E,todo={},[root];D=os.path.expanduser("~/.local/share/semio/own-texts-secured/")+m+"/";os.makedirs(D,exist_ok=True)
while todo:
    part,todo=todo[:40],todo[40:];q=subprocess.run([M.REPO,"fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":part},ensure_ascii=False)],capture_output=True,text=True,timeout=60).stdout
    for x in json.loads(q[q.index("{"):])["result"]["rows"]:
        for n,k,z,ms in x.get("entries") or []:
            if n in("node_modules","target",".DS_Store"):continue
            p=x["dir"]+"/"+n
            if k in("dir","directory","d"):todo.append(p)
            else:E[p]=ms
r=M.read(m,sorted(E),90,25)
if r is None:sys.exit("no clean answer")
for p in sorted(E,key=E.get):
    x=r[p]
    if not x.get("base64"):print("not read",x.get("error"),p[len(root)+1:]);continue
    b=base64.b64decode(x["base64"]);h=hashlib.sha256(b).hexdigest();l=os.path.isfile(L+p)
    if l and hashlib.sha256(open(L+p,"rb").read()).hexdigest()==h:continue
    open(D+h,"wb").write(b);open(D+h+".path","w",encoding="utf8").write(p);print(time.strftime("%d %T",time.localtime(E[p]/1000)),h[:12],"differs from live" if l else "not on live",p[len(root)+1:])
print(time.strftime("%T"),m,len(E),"files looked at; secured in",D)
