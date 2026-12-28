"""🚦️ Everything that can stop a draw browser build and shows without a compiler: size budgets, workspace manifests, mounted files that do not exist, crates used but not declared in the manifest. Run in the repository root; exit 0 = cut now. With a cut directory as argument the mounted files are read there."""
import json,os,re,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__)); root=os.path.abspath(([a for a in sys.argv[1:] if not a.startswith("--")] or ["."])[0]); live=os.getcwd(); bad=[]
sealed=root!=live
env={**os.environ,"SEMIO_LANGUAGE":"en"}
lock=open(os.path.join(root,"🌎️hub/Cargo.lock"),encoding="utf8").read(); graph={}
for block in lock.split("[[package]]")[1:]:
    name=re.search(r'name = "([^"]+)"',block).group(1); deps=re.search(r'dependencies = \[(.*?)\]',block,re.S)
    graph.setdefault(name,set()).update(x.split()[0] for x in re.findall(r'"([^"]+)"',deps.group(1)) if x) if deps else graph.setdefault(name,set())
start=[n for n in graph if n.startswith("semio-hub-draw") or n.startswith("semio-s-artifact-draw")]+[n for n in graph if n=="semio-plugin-describe"]
closure=set(start); todo=list(start)
while todo:
    for d in graph.get(todo.pop(),()):
        if d not in closure: closure.add(d); todo.append(d)
page=set()
for lockfile,engines in (("🧰️framework/Cargo.lock",("semio-framework-surface","semio-framework-editor")),("Cargo.lock",("semio-os-node-graph",))):
    frame={}
    for block in open(os.path.join(root,lockfile),encoding="utf8").read().split("[[package]]")[1:]:
        deps=re.search(r'dependencies = \[(.*?)\]',block,re.S); frame.setdefault(re.search(r'name = "([^"]+)"',block).group(1),set()).update(x.split()[0] for x in re.findall(r'"([^"]+)"',deps.group(1) if deps else ""))
    missing=[n for n in engines if n not in frame]
    if missing: bad.append(f"browser engine not in {lockfile}: {missing}")
    todo=list(engines); done=set()
    while todo:
        n=todo.pop()
        if n not in done: done.add(n); todo+=frame.get(n,())
    page|=done
if not sealed:
    out=subprocess.run(["repo",os.path.join(T,"check-budgets.ts")],capture_output=True,text=True,env=env).stdout
    if "crates counted" not in out: bad.append("budgets: the check gave no result")
    for line in out.splitlines():
        m=re.match(r"OVER \S+ (\S+?):",line)
        if m and m.group(1) in closure|page: bad.append(line)
    run=subprocess.run([sys.executable,os.path.join(T,"check-workspaces.py"),os.path.join(root,"🌎️hub/Cargo.toml")],capture_output=True,text=True)
    lines=(run.stdout+run.stderr).strip().splitlines()
    if run.returncode or len(lines)!=1 or not re.match(r"\d+ manifests$",lines[0]): bad+=["workspace: "+l for l in lines[:8]]
where={}; manifests={}
for base,dirs,files in os.walk(root):
    dirs[:]=[d for d in dirs if d not in("node_modules","target",".git",".cache",".🧬semio") and not d.startswith("🗑️")]
    if "Cargo.toml" in files:
        s=open(os.path.join(base,"Cargo.toml"),encoding="utf8").read(); m=re.search(r'\[package\][^\[]*?\bname\s*=\s*"([^"]+)"',s)
        if m and m.group(1) in closure|page:
            l=re.search(r'\[lib\][^\[]*?\bpath\s*=\s*"([^"]+)"',s); f=os.path.normpath(os.path.join(base,l.group(1) if l else "src/lib.rs"))
            if l or os.path.exists(f): where[m.group(1)]=f
            if m.group(1) in where: manifests[m.group(1)]=s
        tables=re.findall(r"^\[workspace\.dependencies\.([^\]]+)\]",s,re.M)
        if len(tables)!=len(set(tables)): bad.append("declared twice in "+os.path.join(base,"Cargo.toml"))
seen=set()
def visit(f,crate):
    if f in seen: return
    seen.add(f)
    if not os.path.exists(f): bad.append(f"absent file in {crate}: {os.path.relpath(f,root)}"); return
    s=re.sub(r"//[^\n]*","",open(f,encoding="utf8").read())
    for m in re.finditer(r'((?:#\[[^\n]*\]\s*)*)#\[path\s*=\s*"([^"]+)"\]((?:\s*#\[[^\n]*\])*)\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*([;{])',s):
        if m.group(4)==";" and "cfg(" not in m.group(1)+m.group(3):
            p=os.path.normpath(os.path.join(os.path.dirname(f),m.group(2)))
            if m.start()==0 or s.count("{",0,m.start())==s.count("}",0,m.start()): visit(p,crate)
for crate,f in where.items(): visit(f,crate)
names={n.replace("-","_") for n in graph}
def declared(text):
    section=""; found=set()
    for line in text.splitlines():
        h=re.match(r"\s*\[+([^\]]+)\]+",line)
        if h:
            section=h.group(1).strip(); q=re.search(r"(?:^|\.)(?:dev-)?dependencies\.([\w-]+)$",section)
            if q and not section.startswith("workspace"): found.add(q.group(1).replace("-","_"))
            continue
        k=re.match(r'\s*"?([\w-]+)"?(?:\.\w+)?\s*=',line)
        if k and re.search(r"(?:^|\.)(?:dev-)?dependencies$",section) and not section.startswith("workspace"): found.add(k.group(1).replace("-","_"))
    return found
def plain(text):
    keep=lambda m:"" if m.group(0)[0]=="/" else '""' if m.group(0)[0]=="r" else re.sub(r"[{}]","",m.group(0)) if m.group(0)[0]=='"' else "' '"
    return re.sub(r"/\*.*?\*/|//[^\n]*|\br(#*)\".*?\"\1|\"(?:\\.|[^\"\\])*\"|'(?:\\.[^']*|[^'\\])'",keep,text,flags=re.S)
def closing(code,at):
    depth=0
    for m in re.compile(r"[{}]").finditer(code,at):
        depth+=1 if m.group(0)=="{" else -1
        if not depth: return m.end()
    return len(code)
step=re.compile(r'((?:#\[[^\n]*?\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*([;{])|macro_rules!\s*\w+\s*(\{)|(\})|(\{)')
def follow(file):
    code=plain(open(file,encoding="utf8").read()); parts=[]; mounts=[]; folders=[os.path.dirname(file)]; at=last=0
    while True:
        m=step.search(code,at)
        if not m: break
        attributes=m.group(1) or ""; path=re.search(r'\bpath\s*=\s*"([^"]+)"',attributes); at=m.end()
        if m.group(4) or (m.group(3)=="{" and re.search(r"cfg\((?:all\()?test\b",attributes)): parts.append(code[last:m.start()]); at=last=closing(code,m.end()-1)
        elif m.group(3)=="{": folders.append(os.path.normpath(os.path.join(folders[-1],path.group(1) if path else m.group(2))))
        elif m.group(3)==";":
            if path and not re.search(r"cfg\((?:all\()?test\b",attributes): mounts.append(os.path.normpath(os.path.join(folders[-1],path.group(1))))
        elif m.group(6): folders.append(folders[-1])
        elif len(folders)>1: folders.pop()
    return "".join(parts)+code[last:],mounts
quoted={("semio-framework-job-clock","semio_framework_job"),("semio-framework-value-derive-expansion","semio_framework_value"),("semio-framework-value-paged","semio_framework_value")}
for crate,top in where.items():
    have=declared(manifests[crate])|{crate.replace("-","_")}; missing={}; todo=[top]; done=set()
    while todo:
        f=todo.pop()
        if f in done or not os.path.exists(f): continue
        done.add(f); code,mounts=follow(f); todo+=mounts
        for name in re.findall(r"(?<![\w:$])(semio_\w+)\s*::",code)+re.findall(r"\buse\s+(?:::)?(semio_\w+)\b",code):
            if name in names and name not in have and (crate,name) not in quoted: missing.setdefault(name,f)
    bad+=[f"not declared in the manifest of {crate}: {n}, used in {os.path.relpath(f,root)}" for n,f in sorted(missing.items())]
for f in seen:
    if not os.path.exists(f): continue
    kept=[]; names=set(); depth=0
    text=open(f,encoding="utf8").read().replace("\r","")
    text=re.sub(r'r(#+)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|//[^\n]*|/\*.*?\*/',lambda m:"\n"*m.group(0).count("\n"),text,flags=re.S)
    for line in text.split("\n"):
        outer=depth; depth+=line.count("{")-line.count("}")
        if outer: continue
        if line.startswith("#["): kept.append(line); continue
        m=re.match(r"(?:pub(?:\([^)]*\))?\s+)?(?:async\s+|unsafe\s+)*(?:const\s+(?=fn\b))?(fn|struct|enum|trait|type|const|static)\s+(\w+)",line)
        if m and m.group(2)!="_" and not any("cfg" in k for k in kept):
            key=("value" if m.group(1) in("fn","const","static") else "type",m.group(2))
            if key in names: bad.append(f"defined twice in {os.path.relpath(f,root)}: {m.group(2)}")
            names.add(key)
        if line.strip() and not line.startswith("//"): kept=[]
import time
if not sealed:
    fresh=sorted((time.time()-os.path.getmtime(f),f) for f in seen if os.path.exists(f) and time.time()-os.path.getmtime(f)<60)
    if fresh: bad.append(f"files are still arriving: {len(fresh)} in the last minute, newest {fresh[0][0]:.0f} s ago: {os.path.relpath(fresh[0][1],root)}; wait and run again")
called={}; defined=set()
for f in seen:
    if not os.path.exists(f): continue
    s=open(f,encoding="utf8").read(); s=re.sub(r"//[^\n]*","",s)
    defined.update(re.findall(r"\bfn\s+(?:r#)?(\w+)",s)); defined.update(re.findall(r"\b(\w+)\s*:",s)); defined.update(re.findall(r"\$(\w+)",s))
    for m in re.finditer(r"\.(\w+)\(",s): called.setdefault(m.group(1),f)
unknown={n for n in called if n not in defined and not n.isdigit()}
known=os.path.join(T,"known-foreign-methods.txt"); base=set(open(known,encoding="utf8").read().split()) if os.path.exists(known) else set()
if "--learn" in sys.argv: open(known,"w",encoding="utf8").write("\n".join(sorted(base|unknown))+"\n"); print("learned",len(unknown))
elif base: bad+=[f"method defined nowhere: {n} in {os.path.relpath(called[n],root)}" for n in sorted(unknown-base)]
mounted=set()
for crate,top in where.items():
    todo=[top]
    while todo:
        f=todo.pop()
        if f in mounted or not os.path.exists(f): continue
        mounted.add(f); todo+=follow(f)[1]
free={}; bound=set()
for f in mounted:
    raw=plain(open(f,encoding="utf8").read()); code=follow(f)[0]
    bound.update(re.findall(r"\b(?:fn|let|mut|for|ref|struct|macro_rules!|as)\s+(?:mut\s+)?(?:r#)?(\w+)",raw)); bound.update(re.findall(r"\b(\w+)\s*[:,|)@=]",raw)); bound.update(re.findall(r"\$(\w+)",raw))
    for m in re.finditer(r"(?<![\w.:$!#'])([a-z][a-z0-9]*_[a-z0-9_]+)\s*\(",code):
        if not re.search(r"\bfn\s+$",code[max(0,m.start()-12):m.start()]): free.setdefault(m.group(1),f)
bad+=[f"function defined nowhere: {n} in {os.path.relpath(free[n],root)}" for n in sorted(free) if n not in bound]
print(f"{len(closure)} packages below draw, {len(where)} in the tree, {len(seen)} files followed"); print("\n".join(bad) or "clean"); sys.exit(bool(bad))
