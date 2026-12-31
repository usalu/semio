"""🧺️ Makes one stage of everything in a folder that differs on one machine, new and changed files, all or none: only when the whole folder has been quiet for five minutes, read twice a minute apart. A changed file needs its live text named by hand as the text its author started from. Lands nothing. Usage: python3 -u -I whole-folder-stage.py <machine> <folder> <stage name> <title> [--mend=<path below the folder>|<old text>|<new text>, the author's text is secured first]... [--from=<first 8 of live's sum>|<path below the folder>]..."""
import base64,hashlib,json,os,posixpath,re,shutil,subprocess,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
m,root,name,title=sys.argv[1:5];root=root.rstrip("/");start={x[7:].split("|",1)[1]:x[7:].split("|",1)[0] for x in sys.argv[5:] if x.startswith("--from=")}
KEY=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY|AKIA[0-9A-Z]{16}|gh[pousr]_[A-Za-z0-9]{36}")
def no(*w):print(time.strftime("%T"),"NO STAGE:",*w,flush=True);sys.exit(1)
def look():
    E,todo={},[root]
    while todo:
        part,todo=todo[:40],todo[40:];q=subprocess.run([M.REPO,"fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":part},ensure_ascii=False)],capture_output=True,text=True,timeout=60).stdout
        for x in json.loads(q[q.index("{"):])["result"]["rows"]:
            for n,k,z,ms in x.get("entries") or []:
                p=x["dir"]+"/"+n
                if n in("node_modules","target",".DS_Store"):continue
                if k in("dir","directory","d"):todo.append(p)
                else:E[p]=(z,ms)
    if not E:no("no clean listing")
    age=time.time()-max(v[1] for v in E.values())/1000
    if age<300:no("the folder has been quiet for only",int(age),"s")
    r=M.read(m,sorted(E),110,25)
    if r is None or any(not r[p].get("base64") for p in E):no("not every file could be read",[p[len(root)+1:] for p in E if not (r or {}).get(p,{}).get("base64")][:5])
    return {p:base64.b64decode(r[p]["base64"]) for p in E}
sha=lambda b:hashlib.sha256(b).hexdigest();now=lambda p:sha(open(L+p,"rb").read()) if os.path.isfile(L+p) else None
A=look();time.sleep(60);B=look()
if {p:sha(b) for p,b in A.items()}!={p:sha(b) for p,b in B.items()}:no("something changed within the minute")
for x in sys.argv[5:]:
    if x.startswith("--mend="):
        p,old,new=x[7:].split("|");p=root+"/"+p;t=B[p].decode("utf8")
        if t.count(old)!=1:print("no mend needed or possible, the author's own text stays:",p[len(root)+1:],t.count(old),"places");continue
        d=H+"own-texts-secured/"+m+"/"+sha(B[p]);os.makedirs(os.path.dirname(d),exist_ok=True);open(d,"wb").write(B[p]);open(d+".path","w",encoding="utf8").write(p);print("MENDED",p[len(root)+1:],sha(B[p])[:8],"->",sha(t.replace(old,new).encode())[:8]);B[p]=t.replace(old,new).encode()
X={p:b for p,b in B.items() if now(p)!=sha(b)};bases={p:now(p) for p in X}
for p,h in bases.items():
    if h and start.get(p[len(root)+1:])!=h[:8]:no("live's text is not the one named as the author's start:",p[len(root)+1:],h[:8])
    if KEY.search(X[p]):no("looks like a key",p)
have=lambda q:q in B if q.startswith(root+"/") else os.path.exists(L+q)
for p,b in B.items():
    if p.endswith(".rs"):
        t=b.decode("utf8","replace")
        for q in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t)+re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',t):
            if not have(posixpath.normpath(posixpath.dirname(p)+"/"+q)):no("names a file that is nowhere:",p[len(root)+1:],q)
S=H+name+"/"
if os.path.exists(S):no("the stage exists already",name)
for p,b in X.items():os.makedirs(os.path.dirname(S+"tree/"+p),exist_ok=True);open(S+"tree/"+p,"wb").write(b)
json.dump({"version":1,"id":name[:-6],"lane":"agent","title":title,"after":[],"bases":bases,"deletes":[]},open(S+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print(time.strftime("%T"),"STAGE",name,len(X),"files,",sum(h is not None for h in bases.values()),"changed");[print("  ",sha(b)[:8],"changed" if bases[p] else "new    ",p[len(root)+1:]) for p,b in X.items()]
