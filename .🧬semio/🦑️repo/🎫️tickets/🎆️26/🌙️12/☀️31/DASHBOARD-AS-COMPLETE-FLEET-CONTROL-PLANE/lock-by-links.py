#!/usr/bin/env python3
"""🔗️ Completes the root Cargo.lock for a stage that adds crates: links to live, the stage's files over them, only the lock is a real file; Cargo itself completes it, offline, downloads and builds nothing. After the model of cargo-completes-locks.py (LIVE-IS-WHOLE). Refuses when a package from outside changes. Puts the lock, its base and the base's text into the stage. Usage from the checkout root, CARGO and RUSTC set: python3 -I lock-by-links.py <stage folder> <empty work folder> <folder of a registry index>"""
import hashlib,json,os,re,shutil,subprocess,sys
S,W,I=(os.path.realpath(a) for a in sys.argv[1:4]);R=os.getcwd();T=S+"/tree";assert not os.listdir(W) and os.path.isfile("Cargo.lock")
H=W+"-home";os.makedirs(H+"/registry");os.symlink(I,H+"/registry/index");opened=set()
def real(d):
    if d in opened:return
    if d:real(os.path.dirname(d))
    opened.add(d);t=os.path.join(W,d)
    if os.path.islink(t):os.unlink(t)
    os.makedirs(t,exist_ok=True)
    if os.path.isdir(os.path.join(R,d)):
        for n in os.listdir(os.path.join(R,d)):
            if n not in(".cache",".git",".cargo"):os.symlink(os.path.join(R,d,n),os.path.join(t,n))
real("")
for d,_,F in os.walk(T):
    for f in F:
        p=os.path.relpath(os.path.join(d,f),T);real(os.path.dirname(p));t=os.path.join(W,p)
        if os.path.islink(t):os.unlink(t)
        os.symlink(os.path.join(T,p),t)
L=W+"/Cargo.lock";os.unlink(L);old=open("Cargo.lock",encoding="utf8").read();open(L,"w",encoding="utf8").write(old)
def packages(t):
    g=lambda b,k:(re.search(rf'(?m)^{k} = "(.*?)"',b) or [0,None])[1];return {(g(b,"name"),g(b,"version")):(g(b,"source"),g(b,"checksum")) for b in t.split("[[package]]\n")[1:]}
def cargo(*a):
    r=subprocess.run(["nice","-n","19",os.environ["CARGO"],*a,"--offline","--manifest-path",W+"/Cargo.toml"],cwd=H,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True,timeout=300,env={"HOME":H,"CARGO_HOME":H,"PATH":"/usr/bin:/bin","RUSTC":os.environ["RUSTC"]});return r.returncode," ".join(r.stderr.split())[-600:]
c,e=cargo("update","--workspace");print("update",c,e if c else "")
if c:sys.exit(1)
new=open(L,encoding="utf8").read();a,b=packages(old),packages(new);out=lambda d:{k:v for k,v in d.items() if v[0]}
print("own added",sorted(k[0] for k in b if not b[k][0] and k not in a),"own removed",sorted(k[0] for k in a if not a[k][0] and k not in b),"| outside changed",len(set(out(a).items())^set(out(b).items())))
if out(a)!=out(b):sys.exit("outside packages change: not put into the stage")
c,e=cargo("update","--workspace","--locked");print("--locked","fits" if not c else e)
if c:sys.exit(1)
if open("Cargo.lock",encoding="utf8").read()!=old:sys.exit("live's lock moved meanwhile: again")
h=hashlib.sha256(old.encode()).hexdigest();j=json.load(open(S+"/stage.json"));j["bases"]["Cargo.lock"]=h
shutil.copyfile(L,T+"/Cargo.lock");open(f"{S}/base/{h}","w",encoding="utf8").write(old);open(S+"/stage.json","w",encoding="utf8").write(json.dumps(j,ensure_ascii=False,indent=1));print("in the stage",h[:12])
