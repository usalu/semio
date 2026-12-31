"""🪞️ Asks Cargo whether the locks of a stage fit its manifests, without a copy: a folder of links to live in which only the stage's Cargo files are real. `cargo metadata --locked --offline`. Usage, from the checkout root, with CARGO and RUSTC set: python3 -I judge-stage.py <stage folder> <empty work folder> <CARGO_HOME with an index> [workspace…] (default: every workspace whose lock or manifest is in the stage)"""
import os,re,shutil,subprocess,sys
S,W,H=(os.path.realpath(a) for a in sys.argv[1:4]);R=os.getcwd();T=S+"/tree"
files=[os.path.relpath(os.path.join(d,f),T) for d,_,F in os.walk(T) for f in F]
assert not os.path.exists(W) or not os.listdir(W),"work folder is not empty"
opened=set()
def real(d):
    if d in opened:return
    if d:real(os.path.dirname(d))
    opened.add(d);t=os.path.join(W,d)
    if os.path.islink(t):os.unlink(t)
    os.makedirs(t,exist_ok=True)
    if os.path.isdir(os.path.join(R,d)):
        for n in os.listdir(os.path.join(R,d)):
            if n in(".cache",".git",".cargo"):continue
            os.symlink(os.path.join(R,d,n),os.path.join(t,n))
for p in files:
    real(os.path.dirname(p));t=os.path.join(W,p)
    if os.path.islink(t):os.unlink(t)
    os.symlink(os.path.join(T,p),t)
for w in sys.argv[4:] or sorted({os.path.dirname(p) for p in files if p.endswith("Cargo.lock")}):
    r=subprocess.run([os.environ["CARGO"],"metadata","--locked","--offline","--format-version","1","--manifest-path",os.path.join(W,w,"Cargo.toml")],cwd=H,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True,env={"HOME":H,"CARGO_HOME":H,"PATH":"/usr/bin:/bin","RUSTC":os.environ["RUSTC"]});e=" ".join(r.stderr.split())
    print("fits" if r.returncode==0 or re.search("failed to download|unable to get packages|attempting to make an HTTP request",e) else "refused" if "--locked was passed" in e else "not judged",w,"" if r.returncode==0 else e[:420],flush=True)
