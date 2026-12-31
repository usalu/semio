"""🦀️ For the landing, beside dropped-names.py: would a stage leave a mounted Rust module asking for a name its target does not have, a path call with a wrong number of arguments, or a match without a variant the stage adds? Reads the checkout and the stage only, no journal, no store, and compiles nothing.
Judged on live with the stage's text over it: the targets that mount a changed file, their direct users, and, one step further, the users of a user that passes the changed crate's names on (pub use). A user counts when a file of it holds a name the stage takes away, or two variants of an enum the stage adds one to.
Until 1 January both rust-names.py and rust-names-2.py run and either one stops; each finding says which. What is broken on live already is left out. Each parser runs in child processes of at most BATCH targets, one at a time.
Exit 0: nothing new broken (also when the stage has no Rust). 1: new breaks, each named with importer, name and target. 2: could not judge.
Usage: python3 -I rust-stage-next.py <stage name or folder> [--only PART]... [--at-base]
  --only PART  apply only the stage's paths that contain one of the parts, for trying a partial stage
  --at-base    judge against the texts the stage was made from instead of live's, to replay a stage that has landed since"""
import importlib.util as iu,json,os,re,resource,subprocess,sys,time
sys.dont_write_bytecode=True
C=os.path.dirname(os.path.abspath(__file__));z=iu.spec_from_file_location("rust_names_2",C+"/rust-names-2.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs)
BATCH=100;FURTHER=600

def enums(record,inside=()):
    """🔢️ {(inline module, enum name): variants} of one parse record, only enums whose body no macro makes."""
    out={}
    for name,items in record["items"].items():
        for x in items:
            if x["kind"]=="enum" and not x["unsure"]:out.setdefault((inside,name),set()).update(x["variants"])
            if x.get("body"):out.update(enums(x["body"],inside+(name,)))
    return out

def changes(before,after,paths):
    """🔀️ (names the stage takes away, [(file, enum, new variants, old variants)]) over its Rust files."""
    gone=set();added=[]
    for p in paths:
        old=before.read(p)
        if not old:continue
        gone|={n for n,_ in rs.defined(old)-rs.defined(after.read(p))}
        was=enums(before.record(p));now=enums(after.record(p)) if after.read(p) else {}
        added+=[(p,name,sorted(now[inside,name]-was[inside,name]),sorted(was[inside,name])) for inside,name in was.keys()&now.keys() if now[inside,name]-was[inside,name]]
    return gone,added

def trigger(world,gone,added):
    """🪤️ A test for targets: whether one of their files holds a name taken away or two variants of a widened enum. git names the files that hold any of the words, so only those are read; it searches while the targets are being listed."""
    word=re.compile(r"\b(?:"+"|".join(map(re.escape,gone))+r")\b") if gone else None
    paths=[re.compile(r"::\s*("+"|".join(map(re.escape,old))+r")\b") for _,_,_,old in added if len(old)>1]
    words=sorted(gone|{v for _,_,_,old in added if len(old)>1 for v in old})
    git=subprocess.Popen(["git","-c","core.fsmonitor=false","-c","core.quotepath=off","grep","-lwF","--untracked","-f","-","--","*.rs",":!.🧬semio/*"],cwd=world.root,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"})
    git.stdin.write("\n".join(words));git.stdin.close();hits=set();seen={}
    def named():
        if git.returncode is None:
            out=git.stdout.read();error=git.stderr.read()
            if git.wait()>1:raise RuntimeError(error[-300:])
            hits.update(out.split("\n"));hits.update(world.overlay)
        return hits
    def holds(f):
        if f not in seen:
            x=world.fetch(f) or ""
            seen[f]=(bool(word and word.search(x)),[frozenset(p.findall(x)) for p in paths])
        return seen[f]
    def test(root):
        found=[holds(f) for f in world.files(root)&named()]
        return any(w for w,_ in found) or any(len(frozenset().union(*[v[i] for _,v in found]))>1 for i in range(len(paths)))
    return test

def dependents(world):
    """🔗️ A lookup of the manifests that depend on one of a set, parsing only those whose text names it or a workspace alias of it."""
    texts={q:world.read(q) or "" for q in world.all_manifests()};aliases={}
    for q,x in texts.items():
        if "[workspace" not in x:continue
        for key,v in (world.manifest(q) or {}).get("workspace",{}).get("dependencies",{}).items():
            if isinstance(v,dict) and "path" in v:aliases.setdefault(os.path.normpath(os.path.join(os.path.dirname(q),v["path"],"Cargo.toml")),set()).add(key)
    def of(targets):
        names=set()
        for q in targets:
            m=world.manifest(q) or {};names|={m.get("package",{}).get("name"),m.get("lib",{}).get("name")}|aliases.get(q,set())
        names.discard(None)
        if not names:return set()
        word=re.compile("|".join(sorted(map(re.escape,names),key=len,reverse=True)))
        return {q for q,x in texts.items() if word.search(x) and targets&set(world.deps(q).values())}
    return of

def users(world,touched,test):
    """👥️ (direct users, further users looked at, number not looked at) of the touched targets."""
    of=dependents(world);changed={q for q,_,_ in touched};first=of(changed)|changed
    def targets(qs):return[(q,k,r) for q in sorted(qs) for k,r in world.roots(q) if(q,k,r) not in touched]
    def passes(q,onward):
        names=[name for name,target in world.deps(q).items() if target in onward]
        if not names:return False
        line=re.compile(r"\bpub\s+(?:use\s+(?:::)?|extern\s+crate\s+)\{?\s*(?:"+"|".join(map(re.escape,names))+r")\b")
        return any(kind=="lib" and any(line.search(world.fetch(f) or "") for f in world.files(root)) for kind,root in world.roots(q))
    passers={q for q in first-changed if passes(q,changed)}
    second=of(passers)-first;again={q for q in second if passes(q,passers)}
    candidates=[targets(first),targets(second),targets(of(again)-first-second)]
    for group in candidates:
        for _,_,root in group:world.files(root)
    direct,further,beyond=[[t for t in group if test(t[2])] for group in candidates]
    return direct,further[:FURTHER],len(further[FURTHER:])+len(beyond)

def judge(name,base,new,added,targets):
    """⚖️ ({finding: note} new with the stage, how many were there before, peak child bytes) of one parser."""
    found,_,peak=rs.spread(name,new,targets,added if name=="rust-names-2" else (),BATCH)
    old=set();again=sorted({t for _,_,t in found})
    if again:
        before,_,other=rs.spread(name,base,again,(),BATCH);old={k for k,_,_ in before};peak=max(peak,other)
    return {k:v for k,v,_ in found if k not in old},len({k for k,_,_ in found}&old),peak

def blob(sha):
    """🧊️ Text of a journalled content, empty when the stage had no such file."""
    if not sha:return ""
    with open(f"{rs.BLOBS}{sha[:2]}/{sha}",encoding="utf8") as h:return h.read()

def main(stage,only,at_base):
    """🏁️ Judges one stage."""
    start=time.time();S=os.path.join(os.path.expanduser("~/.local/share/semio/"),stage)
    j=json.load(open(S+"/stage.json",encoding="utf8"))
    P=[p for p in [*j["bases"],*(j.get("deletes") or [])] if p.endswith((".rs","Cargo.toml")) and(not only or any(x in p for x in only))]
    if not P:print("[rust] no Rust in",stage);return 0
    new={p:open(S+"/tree/"+p,encoding="utf8").read() if os.path.isfile(S+"/tree/"+p) else "" for p in P}
    base={p:blob(v) for p,v in j["bases"].items() if p.endswith((".rs","Cargo.toml"))} if at_base else {}
    new={**base,**new};after=rs.World(new);live=rs.World(base);rust=[p for p in P if p.endswith(".rs")]
    mounted={p:after.mounters(p) or live.mounters(p) for p in rust};touched=sorted({t for v in mounted.values() for t in v});unmounted=sum(not v for v in mounted.values())
    gone,added=changes(live,after,rust);direct=[];further=[];unseen=0
    if touched and(gone or added):direct,further,unseen=users(after,set(touched),trigger(after,gone,added))
    targets=sorted(set(touched)|set(direct)|set(further));picked=time.time()-start;rs.remember(after)
    print(f"[rust] {stage}: {len(rust)} Rust files, {len(touched)} targets mount them, {len(direct)} direct users, {len(further)} users of a passing crate, picked in {picked:.0f} s",file=sys.stderr,flush=True)
    seen={}
    for name in("rust-names","rust-names-2"):
        seen[name]=judge(name,base,new,added,targets)
        print(f"[rust] {name}: {len(seen[name][0])} new, {time.time()-start:.0f} s, {seen[name][2]>>20} MB",file=sys.stderr,flush=True)
    fresh={};by={}
    for name,(found,_,_) in seen.items():
        for k,v in found.items():fresh.setdefault(k,v);by.setdefault(k,[]).append(name)
    for k,v in sorted(fresh.items()):print(f"[rust] BREAKS {k[1]}  (found by {' and '.join(by[k])})\n  importer {k[0]}\n  target   {k[2]}\n  {v}")
    own=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss;worst=max(v[2] for v in seen.values())
    print(f"[rust] {stage}: {len(rust)} Rust files, {unmounted} mounted nowhere (not judged), {len(targets)} crate targets, {unseen} users not looked at, {len(fresh)} new breaks, {max(v[1] for v in seen.values())} there before; not looked at: names inside macros, behind a cfg or through a struct; {time.time()-start:.0f} s, {own>>20} + {worst>>20} MB")
    return 1 if fresh else 0

if __name__=="__main__":
    args=sys.argv[1:];only=[];at_base="--at-base" in args
    if at_base:args.remove("--at-base")
    while "--only" in args:
        i=args.index("--only");only.append(args[i+1]);del args[i:i+2]
    try:sys.exit(main(args[0],only,at_base))
    except SystemExit:raise
    except Exception as e:print("[rust] could not judge",args[0] if args else "",repr(e)[:600]);sys.exit(2)
