"""🧮️ Asks Cargo for every tracked Cargo.lock of the product on live (not those inside tickets) whether a build with --locked takes it: `cargo metadata --locked --offline` over the live tree, started outside it so that its compiler wrapper is not asked; writes nothing there. Fits also when Cargo stops only at a package file it would have to download, since it compares the lock first. Several homes with an index are asked in order; a package none knows is "not judged".
Usage, from the checkout root: python3 -I accepted-on-live.py <result.tsv> <CARGO_HOME,…> [word in the workspace path…]"""
import collections,concurrent.futures,os,re,shutil,subprocess,sys,time
out,homes,words=sys.argv[1],sys.argv[2].split(","),sys.argv[3:];cargo,rustc=(os.path.realpath(p) if p else None for p in (os.environ.get("CARGO") or shutil.which("cargo"),os.environ.get("RUSTC") or shutil.which("rustc")))
ROOT=os.getcwd();W=sorted({os.path.dirname(p) for p in subprocess.run(["git","ls-files","-z","--","*Cargo.lock"],capture_output=True,text=True,check=True).stdout.split("\0") if p and os.path.isfile(p) and os.path.isfile(os.path.join(os.path.dirname(p),"Cargo.toml"))})
W=[w for w in W if (not w.startswith(".🧬")) and (not words or any(x in w for x in words))]
def judge(w):
    last=("?","")
    for h in homes:
        r=subprocess.run(["nice",cargo,"metadata","--locked","--offline","--format-version","1","--manifest-path",os.path.join(ROOT,w,"Cargo.toml")],cwd=h,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True,env={"HOME":h,"CARGO_HOME":h,"PATH":"/usr/bin:/bin","RUSTC":rustc},timeout=600);e=" ".join(r.stderr.split())
        if r.returncode==0 or re.search(r"failed to download|unable to get packages|attempting to make an HTTP request",e):return w,"fits",""
        if "--locked was passed" in e or "cannot update the lock file" in e:return w,"refused",e[:200]
        last=("not judged",e[:300])
    return (w,*last)
t=time.time();rows=[]
with concurrent.futures.ThreadPoolExecutor(4) as x:
    for row in x.map(judge,W):
        rows.append(row);open(out,"w").write("".join("\t".join(r)+"\n" for r in rows))
print(len(W),"workspaces,",dict(collections.Counter(r[1] for r in rows)),f"{time.time()-t:.0f} s")
for r in rows:
    if r[1]!="fits":print(*r[1:2],r[0],"|",r[2][:170])
