import os,re,subprocess,sys
R="/Users/ueli/Documents/semio"
env={**os.environ,"CARGO_TARGET_DIR":"/Users/ueli/.cache/semio/fleet-opt-check","RUSTC_WRAPPER":"","CARGO_BUILD_RUSTC_WRAPPER":"","CARGO_BUILD_RUSTC":"rustc"}
index={}
def build():
    out=subprocess.run(["grep","-rl","--include=Cargo.toml","^name = ","🧰️framework","✏️s","🏢️semio-tech","🌎️hub"],cwd=R,capture_output=True,text=True).stdout.split("\n")
    for f in filter(None,out):
        if "node_modules" in f or "/target/" in f: continue
        m=re.search(r'^\[package\][^\[]*?^name = "([^"]+)"',open(os.path.join(R,f),encoding="utf-8").read(),re.M|re.S)
        if m: index.setdefault(m.group(1),[]).append(os.path.dirname(os.path.join(R,f)))
build()
fixed=[]
for _ in range(60):
    r=subprocess.run(["cargo","metadata","--format-version","1","--manifest-path","Cargo.toml"],cwd=R,env=env,capture_output=True,text=True)
    if r.returncode==0: print("OK",len(fixed));break
    m=re.search(r"no matching package named `([^`]+)` found\nlocation searched: (.+)\nrequired by package `[^ ]+ v[^ ]+ \(([^)]+)\)`",r.stderr)
    if not m: print("STOP",r.stderr[:600]);break
    name,_,req=m.groups();c=index.get(name,[])
    if len(c)!=1: print("AMBIGUOUS",name,c);break
    mf=os.path.join(req,"Cargo.toml");s=open(mf,encoding="utf-8").read()
    pat=re.compile(r'^('+re.escape(name)+r'\s*=\s*\{[^}]*?path\s*=\s*")([^"]+)(")',re.M)
    mm=pat.search(s)
    if not mm: print("NOLINE",name,mf);break
    new=os.path.relpath(c[0],req)
    open(mf,"w",encoding="utf-8").write(s[:mm.start(2)]+new+s[mm.end(2):])
    fixed.append((mf.replace(R+"/",""),name,mm.group(2),new))
for f in fixed: print(f)
