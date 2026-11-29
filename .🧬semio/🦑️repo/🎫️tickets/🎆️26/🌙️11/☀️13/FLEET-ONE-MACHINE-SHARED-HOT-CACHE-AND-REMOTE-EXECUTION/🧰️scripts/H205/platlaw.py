"""H205: derives the platform verdicts of the three suite route tables from the evidence with the Python oracle. usage: platlaw.py [root-override-dir] ; env TABLE_<name>=path overrides a table file"""
import json,os,re,sys
R="/Users/ueli/Documents/semio"
PROC=R+"/🧰️framework/🔨️modules/🏃️process"
LIB=R+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
SU=PROC+"/🧪️testing/🗂️suites"
sys.path.insert(0,SU+"/🖥️platforms/🧪️tests/🐍️oracle")
import importlib.util
spec=importlib.util.spec_from_file_location("orc",SU+"/🖥️platforms/🧪️tests/🐍️oracle/🐍️.py");orc=importlib.util.module_from_spec(spec);spec.loader.exec_module(orc)
rules=orc.compile_policy(json.load(open(SU+"/🖥️platforms/🔣️.json",encoding="utf8")))
proto=json.load(open(SU+"/🧬️schema/🔣️.json",encoding="utf8"))["definitions"]["Protocol"]["const"]
pats=[re.compile(p) for p in proto["importPatterns"]]
roots={"process":PROC,"caching":LIB+"/⚡️caching","build":LIB+"/🏗️build"}
tabs={"process":SU+"/🔣️.json","caching":LIB+"/⚡️caching/🗂️suites/🔣️.json","build":LIB+"/🏗️build/🗂️suites/🔣️.json"}
for k in tabs:
    if os.environ.get("TABLE_"+k):tabs[k]=os.environ["TABLE_"+k]
STAGES=[d for d in os.environ.get("STAGES","").split(":") if d]
def staged(abs_path):
    for d in STAGES:
        p=d+abs_path[len(R):]
        if os.path.exists(p):return p
    return None
def rd(p):
    q=staged(p) or p
    return open(q,encoding="utf8",errors="replace").read()
def stage_files(root):
    out=set()
    for d in STAGES:
        base=d+root[len(R):]
        for dd,names,files in os.walk(base):
            for n in files:out.add(R+os.path.join(dd,n)[len(d):])
    return out
def discover(root):
    cand=set()
    for d,names,files in os.walk(root,followlinks=False):
        names[:]=[n for n in names if n not in proto["skippedDirectories"] and not os.path.islink(os.path.join(d,n))]
        for n in files:
            p=os.path.join(d,n)
            if not os.path.islink(p):cand.add(p)
    cand|=stage_files(root)
    found=[]
    for p in cand:
        rel=os.path.relpath(p,root).split(os.sep)
        if proto["testDirectory"] not in rel[:-1] or not p.endswith(proto["extension"]) or any(x in proto["skippedDirectories"] for x in rel):continue
        if any(x.search(rd(p)) for x in pats):found.append("/".join(rel))
    return sorted(found)
def sorted_causes(files,root):
    found=set()
    for f in files:found.update(orc.evidence(rd(os.path.normpath(os.path.join(root,f))),rules)["unconditioned"])
    return [c[0] for c in rules["causes"] if c[0] in found]
def route(disc,t):
    helpers=set(t["helpers"]);own={}
    for f in disc:
        if f in helpers:continue
        ch=[s for s in t["suites"] if "testNamePattern" not in s and f in s.get("files",[])]
        if not ch:
            best=-1
            for s in t["suites"]:
                for tree in s.get("trees",[]):
                    pre=tree.rstrip("/")+"/"
                    if f.startswith(pre):
                        if len(pre)>best:best,ch=len(pre),[s]
                        elif len(pre)==best and s not in ch:ch.append(s)
        al=ch+[s for s in t["suites"] if "testNamePattern" in s and f in s.get("files",[])]
        if al:own[f]=al
    return own
ci=json.load(open(LIB+"/🏗️build/🧾️ci-report/🗂️suites/🔣️.json",encoding="utf8"))["mustRun"]
need={h:{r["table"]+"/"+r["suite"] for r in ci["all"]+ci[h]} for h in ["darwin","linux","win32"]}
hosts=["darwin","linux","win32"]
out={}
for name,root in roots.items():
    t=json.loads(rd(tabs[name]));disc=discover(root);own=route(disc,t);known=set(disc)
    for s in t["suites"]:
        files=sorted({f for f,o in own.items() if s in o}|{f for f in s.get("files",[]) if f not in known})
        if s.get("function"):files.append(s["function"]["module"])
        c=sorted_causes(files,root)
        key=name+"/"+s["id"]
        want=(hosts,[]) if (not c or key in need["win32"]) else (["darwin","linux"],c)
        have=(s.get("platforms"),s.get("platformCauses",[]))
        out[key]=(have,want,len(files))
bad={k:v for k,v in out.items() if v[0][0]!=v[1][0] or v[0][1]!=v[1][1]}
if __name__=="__main__":
    print(len(out),"suites",len(bad),"out of step")
    for k,(h,w,n) in sorted(bad.items()):print(k,n,"declared",h[0],h[1],"evidence",w[0],w[1])
if __name__=="__main__":
    projs={"process":PROC+"/📋️project.json","caching":LIB+"/⚡️caching/📋️project.json","build":LIB+"/⚡️caching/📋️project.json"}
    open_=[]
    for k,(h,w,n) in sorted(out.items()):
        name,sid=k.split("/",1)
        if "win32" in w[0]:continue
        ts=json.loads(rd(projs[name]))["targets"];by={}
        for tn,row in ts.items():
            m=re.search(r" test (\S+)$",row.get("options",{}).get("command",""))
            if m:by[m.group(1)]=tn
        t=ts.get(by.get(sid,""))
        if not t or t.get("cache")is not False or t.get("metadata",{}).get("semio",{}).get("cache",{}).get("class")!="live":open_.append(k)
    print("uncacheable-law open after correction:",open_)
