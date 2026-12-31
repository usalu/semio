"""🔎️ What a source folder laid by crate-folder.py brings to a worker beside plain sources: its crates with a build script, its macro libraries, whether their files are live's, and whether its locks name an external package live's lock does not. Reads only.
Usage: python3 -I folder-proof.py <folder> [--stage=<name>]"""
import hashlib,os,re,sys
os.chdir("/Users/ueli/Documents/semio");F=os.path.abspath(sys.argv[1])+"/";S=next((os.path.expanduser("~/.local/share/semio/")+a[8:]+"/tree/" for a in sys.argv if a.startswith("--stage=")),None)
h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;C=set(open(F.rstrip("/")+".crates.txt",encoding="utf8").read().split());A=[os.path.relpath(os.path.join(d,f),F) for d,_,n in os.walk(F) for f in n]
D={p for p in A if h(F+p)!=h(p)};own={p for p in D if S and h(S+p)==h(F+p)};print(len(A),"files,",len(D),"differ from live,",len(own),"of them the stage's; others:",sorted(D-own)[:12]);build=[];macro=[]
for p in A:
    if os.path.basename(p)!="Cargo.toml":continue
    t=open(F+p,encoding="utf8").read();n=re.search(r'(?ms)^\[package\].*?^name\s*=\s*"([^"]+)"',t)
    if not n or n[1] not in C:continue
    d=os.path.dirname(p)
    if re.search(r'(?m)^build\s*=\s*"',t) or os.path.isfile(F+d+"/build.rs") or os.path.isfile(d+"/build.rs"):build.append((n[1],(re.search(r'(?m)^build\s*=\s*"([^"]+)"',t) or ["","build.rs"])[1],d))
    if re.search(r"(?m)^proc-macro\s*=\s*true",t):macro.append((n[1],d))
print(len(C),"crates; build scripts:",[(a,b) for a,b,_ in build] or "none")
for n,d in macro:
    r=os.path.dirname(os.path.dirname(d));print("macro",n,"| differs from live:",[p for p in D if p.startswith(r+"/") and p.endswith((".rs",".toml"))] or "none")
pk=lambda p:{m.groups() for m in re.finditer(r'(?m)^name = "([^"]+)"\nversion = "([^"]+)"\nsource = "([^"]+)"',open(p,encoding="utf8").read())}
for p in A:
    if os.path.basename(p)=="Cargo.lock":print("lock",p[-90:],"same bytes as live" if p not in D else "differs","| external not in live's:",sorted(pk(F+p)-pk(p)) if os.path.isfile(p) else "no lock on live")
