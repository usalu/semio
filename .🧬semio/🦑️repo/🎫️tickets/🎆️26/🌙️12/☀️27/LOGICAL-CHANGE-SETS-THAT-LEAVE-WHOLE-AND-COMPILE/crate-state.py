"""🧮️ Compares one folder on live with the same folder on one machine: what differs, what is only there, when each was last written, and which files live's and the machine's Rust there name without having them. Reads only. Usage: python3 -I crate-state.py <machine> <folder>"""
import base64,hashlib,json,os,posixpath,re,subprocess,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
m,root=sys.argv[1],sys.argv[2].rstrip("/");E={};todo=[root]
while todo:
    part,todo=todo[:40],todo[40:]
    q=subprocess.run([M.REPO,"fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":part},ensure_ascii=False)],capture_output=True,text=True,timeout=60).stdout
    for x in json.loads(q[q.index("{"):])["result"]["rows"]:
        for n,k,z,ms in x.get("entries") or []:
            p=x["dir"]+"/"+n
            if k in("dir","directory","d"):todo.append(p)
            else:E[p]=(z,ms)
live={posixpath.join(d,f)[len(L):] for d,_,F in os.walk(L+root) for f in F if f!=".DS_Store"}
near=[p for p in E if p not in live or os.path.getsize(L+p)!=E[p][0] or E[p][1]/1000>time.time()-10800]
r=M.read(m,near,90,20) or {} if near else {};B={}
for p in near:
    x=r.get(p) or {}
    if x.get("base64"):B[p]=base64.b64decode(x["base64"])
    if x.get("sha256") and p in live and hashlib.sha256(open(L+p,"rb").read()).hexdigest()==x["sha256"]:continue
    print(time.strftime("%T",time.localtime(E[p][1]/1000)),"ONLY THERE" if p not in live else "DIFFERS   ",str(x.get("sha256") or x.get("error"))[:8],p[len(root)+1:])
print("files there",len(E),"on live",len(live),"| only on live:",sorted(p[len(root)+1:] for p in live-set(E))[:12],"| last written there",time.strftime("%T",time.localtime(max(v[1] for v in E.values())/1000)))
def missing(text,have):
    for p,t in text.items():
        if p.endswith(".rs"):
            for q in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t)+re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',t):
                q=posixpath.normpath(posixpath.dirname(p)+"/"+q)
                if not have(q):yield p[len(root)+1:],q[len(root)+1:] if q.startswith(root) else q
A={p:open(L+p,encoding="utf8",errors="replace").read() for p in live if p.endswith(".rs")}
print("LIVE names without having:",sorted(set(missing(A,lambda q:os.path.exists(L+q)))))
A.update({p:b.decode("utf8","replace") for p,b in B.items()});print(m,"names without having:",sorted(set(missing(A,lambda q:q in E or(not q.startswith(root) and os.path.exists(L+q))))))
