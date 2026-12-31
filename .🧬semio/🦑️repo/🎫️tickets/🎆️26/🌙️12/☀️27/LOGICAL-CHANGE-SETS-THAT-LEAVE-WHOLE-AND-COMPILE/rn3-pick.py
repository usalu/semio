"""🔬️ Times the steps by which rust-stage-next.py picks its targets for one stage, without judging.
Usage: python3 -I rn3-pick.py <stage name> [--at-base] [--only PART]..."""
import importlib.util as iu,json,os,sys,time,resource
sys.dont_write_bytecode=True
C=os.path.dirname(os.path.abspath(__file__));z=iu.spec_from_file_location("g",C+"/rust-stage-next.py");g=iu.module_from_spec(z);z.loader.exec_module(g);rs=g.rs
args=sys.argv[1:];at="--at-base" in args;only=[args[i+1] for i,a in enumerate(args) if a=="--only"]
S=os.path.expanduser("~/.local/share/semio/")+args[0];j=json.load(open(S+"/stage.json",encoding="utf8"))
def step(label,fn):
    """⏱️ Runs one step and prints its wall and processor time."""
    a=time.time();b=time.process_time();out=fn();print(f"{label}: {time.time()-a:.0f} s wall, {time.process_time()-b:.1f} s cpu",flush=True);return out
P=[p for p in j["bases"] if p.endswith((".rs","Cargo.toml")) and(not only or any(x in p for x in only))]
base={p:g.blob(v) for p,v in j["bases"].items() if p.endswith((".rs","Cargo.toml"))} if at else {}
new={**base,**{p:open(S+"/tree/"+p,encoding="utf8").read() for p in P}};after=rs.World(new);live=rs.World(base);rust=[p for p in P if p.endswith(".rs")]
touched=step("targets that mount a changed file",lambda:{t for p in rust for t in after.mounters(p)})
gone,added=step("names taken away and variants added",lambda:g.changes(live,after,rust))
print(len(touched),"touched;",len(gone),"gone:",sorted(gone)[:30],"; added:",[(a[1],a[2]) for a in added])
if gone or added:
    test=step("git grep",lambda:g.trigger(after,gone,added))
    direct,further,unseen=step("users",lambda:g.users(after,touched,test))
    print(len(direct),"direct,",len(further),"further,",unseen,"not looked at")
step("keep the mount lists",lambda:rs.remember(after))
print(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss>>20,"MB")
