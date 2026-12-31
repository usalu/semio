"""🧩️ Lets Cargo itself bring the lock of a workspace in line with its manifests: in a folder of links to live only the Cargo.lock is a real file, and `cargo update --workspace` keeps every locked outside version it can. It asks an index only, downloads no package, builds nothing and runs no script. Outside packages are compared before and after by version and checksum. A lock without an outside change goes into the stage; the others are only named, package by package, with who asks for them. Usage, from the checkout root, with CARGO and RUSTC set: python3 -I cargo-completes-locks.py <stage id> <empty work folder> <CARGO_HOME> <table.md> [--offline] [--with-outside-changes: put those in the stage too, for a decision] <workspace…>"""
import collections,hashlib,json,os,re,shutil,subprocess,sys,time
off,keep="--offline" in sys.argv,"--with-outside-changes" in sys.argv;A=[a for a in sys.argv[1:] if a not in("--offline","--with-outside-changes")];name,W,H,out,spaces=A[0],os.path.realpath(A[1]),os.path.realpath(A[2]),A[3],A[4:];R=os.getcwd();S=os.path.expanduser(f"~/.local/share/semio/{name}-stage")
assert not os.listdir(W) and not os.path.exists(S);opened=set();B={}
def real(d):
    if d in opened:return
    if d:real(os.path.dirname(d))
    opened.add(d);t=os.path.join(W,d)
    if os.path.islink(t):os.unlink(t)
    os.makedirs(t,exist_ok=True)
    for n in os.listdir(os.path.join(R,d)):
        if n not in(".cache",".git",".cargo"):os.symlink(os.path.join(R,d,n),os.path.join(t,n))
def packages(t):
    out={}
    for b in t.split("[[package]]\n")[1:]:
        g=lambda k:(re.search(rf'(?m)^{k} = "(.*?)"',b) or [0,None])[1];out[g("name"),g("version")]=(g("source"),g("checksum"),re.findall(r'(?m)^ "([^"]+)"',b))
    return out
def run(w,*more):
    r=subprocess.run(["nice","-n","19",os.environ["CARGO"],"update","--workspace",*more,"--manifest-path",os.path.join(W,w,"Cargo.toml")],cwd=H,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True,timeout=240,env={"HOME":H,"CARGO_HOME":H,"PATH":"/usr/bin:/bin","RUSTC":os.environ["RUSTC"]});return r.returncode," ".join(r.stderr.split())
page=[]
for w in spaces:
    p=os.path.join(w,"Cargo.lock");real(w);t=os.path.join(W,p);os.unlink(t);shutil.copyfile(p,t);old=open(p,encoding="utf8").read();c,e=run(w,*(["--offline"] if off else []));new=open(t,encoding="utf8").read();a,b=packages(old),packages(new)
    if c:print("CARGO REFUSES",w,e[:300]);page.append(f"\n## {w}\n\nCargo refuses: {e[:400]}\n");continue
    x={k:v for k,v in a.items() if v[0]};y={k:v for k,v in b.items() if v[0]};gone=sorted(set(x)-set(y));come=sorted(set(y)-set(x));sums=[k for k in set(x)&set(y) if x[k][:2]!=y[k][:2]];c2,e2=run(w,"--locked",*(["--offline"] if off else []))
    print(w,"| outside: added",len(come),"removed",len(gone),"checksum changed",len(sums),"| own added",len([k for k in b if not b[k][0] and k not in a]),"removed",len([k for k in a if not a[k][0] and k not in b]),"| --locked:","fits" if not c2 else e2[:120],flush=True)
    if come or gone or sums:
        who=lambda P,k:sorted(n[0] for n,v in P.items() if any(d.split(" ")[0]==k[0] and (len(d.split(" "))==1 or d.split(" ")[1]==k[1]) for d in v[2]))[:4]
        page.append(f"\n## {w}\n\n| Package | Now | Proposed | Asked for by |\n|---|---|---|---|\n"+"".join(f"| {n} | {', '.join(v for m,v in gone if m==n) or '–'} | {', '.join(v for m,v in come if m==n) or '–'} | {', '.join(who(b if any(m==n for m,_ in come) else a,next(k for k in come+gone if k[0]==n)))} |\n" for n in sorted({k[0] for k in come+gone})))
    if new!=old and not c2 and (keep or not(come or gone or sums)):
        q=f"{S}/tree/{p}";os.makedirs(os.path.dirname(q),exist_ok=True);shutil.copyfile(t,q);B[p]=hashlib.sha256(old.encode()).hexdigest()
    elif new==old:page.append(f"\n## {w}\n\nThe lock of live fits as it is.\n")
if B:json.dump({"version":1,"id":name,"lane":"agent","title":"Lock files fit their manifests again: completed by Cargo itself"+(", outside packages change: decide first" if keep else ", no outside package changes"),"after":[],"deletes":[],"bases":B},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
open(out,"w").write(f"# 🧩️ Locks completed by Cargo itself, {time.strftime('%d %B, %H:%M')}\n\nIn the stage without an outside change: {len(B)}\n"+"".join(f"- `{p}`\n" for p in B)+"".join(page));print(len(B),"in the stage")
