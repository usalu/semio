#!/usr/bin/env python3
"""📂️ secure-folder.py <machine, m06> <folder from the root of the checkout>: asks the machine itself what lies in the folder and below it (mesh verb `listing`), reads every text there and secures those that are neither live's nor were ever carried by a journal, new files too. Unlike secure-own.py it does not depend on the hub's old list. Reads the machine, changes nothing there. Start it with `light-keeper.py apart`."""
import fcntl,importlib.util,json,os,subprocess,sys
s=importlib.util.spec_from_file_location("o",os.path.dirname(os.path.abspath(__file__))+"/own-texts.py");o=importlib.util.module_from_spec(s);s.loader.exec_module(o)
def listing(m,dirs):
    with open(o.S+f"mesh-one-{m}.lock","w") as h:
        fcntl.flock(h,fcntl.LOCK_EX);t=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--input=-","--json","--language=en"],input=json.dumps({"dirs":dirs},ensure_ascii=False).encode(),capture_output=True,timeout=120,cwd=o.L).stdout.decode(errors="replace")
    d=json.JSONDecoder()
    for k,c in enumerate(t):
        if c=="{":
            try:x=d.raw_decode(t[k:])[0]
            except ValueError:continue
            x=x.get("result",x) if isinstance(x,dict) else {}
            if isinstance(x,dict) and "rows" in x:return x["rows"],x.get("rest") or []
    return None,dirs
m,root=sys.argv[1],sys.argv[2].rstrip("/");todo=[root];files=[]
while todo:
    part,todo=todo[:40],todo[40:];rows,rest=listing(m,part)
    if rows is None:sys.exit("no answer for "+", ".join(part[:3]))
    todo+=[r if isinstance(r,str) else r.get("dir") for r in rest]
    for r in rows:
        for e in r["entries"]:
            if e[1]=="d" and e[0] not in("node_modules","🗑️generated"):todo.append(r["dir"]+"/"+e[0])
            elif e[1]=="f" and not e[0].startswith("._") and e[2]<900000:files.append(r["dir"]+"/"+e[0])
print(len(files),"files there",flush=True);got={}
for i in range(0,len(files),12):got.update(o.ask(m,files[i:i+12]) or {})
x={v for p,v in got.items() if v and len(v)==64 and v!=o.sha(o.L+p)};c=o.carried(x);n=0
for p in files:
    v=got.get(p)
    if v is None or len(v)!=64:print("NOT READ",p[-90:])
    elif v in x and v not in c:n+=1;print("SECURED" if o.secure("g1-"+m,p,v) else "NOT SECURED",v[:8],"NEW FILE" if not os.path.exists(o.L+p) else "other than live","|",p[len(root)+1:])
print(n,"own texts,",len(got),"read of",len(files))
