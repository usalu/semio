#!/usr/bin/env python3
"""🔒️ locks-of-a-manifest.py <stage> | --test: a stage that changes what a Cargo.toml depends on also has to bring every Cargo.lock that names this crate; otherwise every build with `--locked` that opens today is closed by the landing (`hub-red-mends-2`, 1 January, 05:04: one new dependency, 19 locks, none in the stage). Compares the dependency names of each manifest with live and looks at all locks in version control. Exit 0: nothing of the kind, or all locks are there with the new dependency; 1: some lack it, they are named. A lock that Cargo refuses on live today already is not closed by the landing: the stage names it in `"locksOutdatedToday"`, path to the sum (12 signs or more) of live's text it was judged on; another text stops again. What a crate needs only for its tests stands in the lock of its own workspace and in no other (root and thumbnail, 1 January 2027, 11:03). Names only; versions and features are Cargo's to judge. Reads only."""
import hashlib,json,os,re,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
rd=lambda p:open(p,encoding="utf8").read() if os.path.isfile(p) else ""
def manifest(t,tests=True):
    """📦️ The crate's name and the packages it depends on, renamed ones by their real name."""
    name=None;deps=set();part=""
    for l in t.split("\n"):
        l=l.split("#",1)[0].strip()
        if l.startswith("["):
            part=l.strip("[] ");m=re.match(r"(?:target\..*\.)?(?:dev-|build-)?dependencies\.(.+)$",part)
            if m and (tests or "dev-dependencies" not in part):deps.add(m[1].strip('"'))
            continue
        m=re.match(r'([\w."-]+)\s*=\s*(.*)$',l)
        if not m:continue
        if part=="package" and m[1]=="name":name=m[2].strip('" ')
        elif re.search(r"(^|\.)(dev-|build-)?dependencies$",part) and (tests or not part.endswith("dev-dependencies")):
            real=re.search(r'package\s*=\s*"([^"]+)"',m[2]);deps.add(real[1] if real else m[1].split(".")[0].strip('"'))
    return name,deps
def renamed(t):
    """🏷️ The names a workspace gives to packages that are called otherwise: alias to package."""
    out={};part=""
    for l in t.split("\n"):
        l=l.split("#",1)[0].strip()
        if l.startswith("["):part=l.strip("[] ");continue
        real=re.search(r'(?:^|[\s{,])package\s*=\s*"([^"]+)"',l)
        if not real:continue
        m=re.match(r'workspace\.dependencies\."?([\w-]+)"?$',part)
        if m:out[m[1]]=real[1]
        elif part=="workspace.dependencies":out[l.split("=",1)[0].strip().strip('"')]=real[1]
    return out
def home(path,read):
    """🏡️ The folder of the workspace a manifest belongs to: the one its package names, else the nearest at or above it."""
    d=os.path.dirname(path);t=read(path);m=re.search(r'^\[package\][^\[]*?^workspace\s*=\s*"([^"]+)"',t,re.S|re.M)
    if m:r=os.path.normpath(os.path.join(d,m[1]));return "" if r=="." else r
    while not re.search(r"^\[workspace[\].]",read(os.path.join(d,"Cargo.toml")),re.M):
        if not d:return ""
        d=os.path.dirname(d)
    return d
def edges(lock,name):
    """🔗️ The packages a lock lets this crate depend on, None when it does not name the crate."""
    got=None
    for b in lock.split("[[package]]")[1:]:
        if f'\nname = "{name}"\n' in b:d=re.search(r"^dependencies = \[(.*?)^\]",b,re.S|re.M);got=(got or set())|({x.split(" ")[0] for x in re.findall(r'"([^"]+)"',d[1])} if d else set())
    return got
def outdated(named,text):
    """🕰️ Whether the stage names exactly this text of live as out of date today."""
    return bool(named) and len(named)>=12 and hashlib.sha256(text).hexdigest().startswith(named)
def judge(changes,locks):
    """⚖️ changes: crate to (added, removed) for every lock, and as third and fourth the folder of its workspace and the same two for the lock there, with what its tests need; locks: path to text as it would be after the landing. Gives the locks that do not fit."""
    bad=[]
    for p,t in locks.items():
        for n,c in changes.items():
            add,gone=c[3] if len(c)>2 and os.path.dirname(p)==c[2] else c[:2];e=edges(t,n)
            if e is not None and (add-e or gone&e):bad.append((p,n,sorted(add-e),sorted(gone&e)))
    return bad
def main(stage):
    tree=S+stage.removesuffix("-stage")+"-stage/tree/";mine=[os.path.relpath(os.path.join(a,f),tree) for a,_,g in os.walk(tree) for f in g];changes={}
    for p in mine:
        if p.endswith("Cargo.toml"):
            now=lambda q:rd(tree+q) or rd(L+q);n,new=manifest(rd(tree+p));_,old=manifest(rd(L+p));_,plain=manifest(rd(tree+p),False);_,was=manifest(rd(L+p),False);d=home(p,now)
            if n and (new,plain)!=(old,was):to=renamed(now(os.path.join(d,"Cargo.toml")));real=lambda x:{to.get(y,y) for y in x};changes[n]=(real(plain-was),real(was-plain),d,(real(new-old),real(old-new)))
    if not changes:print("MANIFESTS: no dependency changes");return 0
    all_=subprocess.run(["git","ls-files","-z","--","*Cargo.lock"],cwd=L,capture_output=True,text=True,check=True).stdout.split("\0");paths={p for p in all_ if p}|{p for p in mine if p.endswith("Cargo.lock")}
    bad=judge(changes,{p:rd(tree+p) or rd(L+p) for p in paths});known=json.load(open(tree+"../stage.json",encoding="utf8")).get("locksOutdatedToday") or {};old=[b for b in bad if outdated(known.get(b[0]),open(L+b[0],"rb").read() if os.path.isfile(L+b[0]) else b"") and not os.path.isfile(tree+b[0])];bad=[b for b in bad if b not in old]
    if old:print(len(old),"locks do not fit and did not today either, named with live's sum:",", ".join(b[0].split("🔌️plugins/")[-1][-40:] for b in old[:20]))
    for n,(_,_,_,(a,g)) in changes.items():print("MANIFEST",n,"| new:",", ".join(sorted(a)) or "-","| gone:",", ".join(sorted(g)) or "-")
    for p,n,a,g in bad[:30]:print("LOCK DOES NOT FIT:",p,"|",n,"lacks",a or "-","still has",g or "-")
    print(f"MANIFESTS: {len(changes)} change, {len(paths)} locks looked at, {len(bad)} would not fit");return 1 if bad else 0
def test():
    n,d=manifest('[package]\nname = "a"\n[dependencies]\nx = { path = "../x" }\ny = { package = "real-y", version = "1" } # note\nz.workspace = true\n[dev-dependencies]\nt = "1"\n[target.\'cfg(unix)\'.dependencies]\nu = "1"\n[dependencies.w]\nversion = "1"\n[features]\nq = []\n');assert n=="a" and d=={"x","real-y","z","t","u","w"},(n,d)
    k=lambda deps:'[[package]]\nname = "a"\nversion = "1"\ndependencies = [\n'+"".join(f' "{x}",\n' for x in deps)+']\n';c={"a":({"n"},{"o"})}
    dv='[package]\nname = "a"\nworkspace = "../.."\n[dependencies]\nx = "1"\nboth = "1"\n[dev-dependencies]\nt = "1"\nboth = "1"\n[dev-dependencies.w]\nversion = "1"\n';assert manifest(dv)[1]=={"x","both","t","w"} and manifest(dv,False)[1]=={"x","both"} and home("m/a/b/Cargo.toml",lambda q:dv)=="m" and home("a/b/Cargo.toml",lambda q:dv)=="" and home("m/b/Cargo.toml",lambda q:{"m/Cargo.toml":"[workspace]\n"}.get(q,""))=="m"
    lk='[[package]]\nname = "a"\nversion = "1"\ndependencies = [\n "x",\n]\n';ch={"a":({"x"},set(),"m",({"x","t"},set()))};assert judge(ch,{"o/Cargo.lock":lk})==[] and judge(ch,{"m/Cargo.lock":lk})==[("m/Cargo.lock","a",["t"],[])],"what only tests need stands in the own workspace's lock alone"
    w='[workspace]\n[workspace.dependencies]\nq = { package = "real-q", path = "x" }\nplain = "1"\n[workspace.dependencies.b]\npackage = "real-b"\npath = "y"\n';assert renamed(w)=={"q":"real-q","b":"real-b"}
    h=hashlib.sha256(b"old").hexdigest();assert outdated(h[:12],b"old") and not outdated(h[:12],b"new") and not outdated(h[:6],b"old") and not outdated(None,b"old");assert judge(c,{"l":k(["n 1.0"])})==[] and judge(c,{"l":k(["o"])})==[("l","a",["n"],["o"])] and judge(c,{"l":"[[package]]\nname = \"b\"\n"})==[] and edges(k([]),"a")==set();print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.argv[1]) if len(sys.argv)==2 else __doc__)
