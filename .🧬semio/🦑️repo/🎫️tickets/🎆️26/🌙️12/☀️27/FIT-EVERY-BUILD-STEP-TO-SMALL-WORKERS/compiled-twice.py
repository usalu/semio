"""🔁 Of the crates play's jobs compiled since the macro repair: which were new to the fleet, and which were compiled although a job that had ENDED before this one began had begun them already (reading only). A job's crates are known by name only; a crate Cargo builds for two targets or feature sets has one name, so a hit here is a suspicion and not a proof. Per job: new names, compiled by the counter, missed names that were built before, and the compiled units no new name can explain. usage: python3 -I compiled-twice.py [<folder of the pool>] [<from>]"""
import collections,glob,json,os,re,sys
D=sys.argv[1] if len(sys.argv)>1 else os.path.expanduser("~/.local/share/semio/rce-logs/20261231");since=sys.argv[2] if len(sys.argv)>2 else "2027-01-01T00:23"
jobs=[]
for p in glob.glob(D+"/*.results.jsonl"):
    for line in open(p,encoding="utf8"):
        try:r=json.loads(line)
        except ValueError:continue
        if r.get("from","")<since or not r.get("id","").startswith("play-") or not isinstance(r.get("units"),str):continue
        out=glob.glob(f"{D}/queue-*-{glob.escape(r['id'])}.out")
        if not out:continue
        t=open(out[0],errors="replace").read();begun=[(n.replace("-","_"),v) for n,v in re.findall(r"^\s+Compiling (\S+) v(\S+)",t,re.M)]
        if len(begun)<50:continue
        miss={}
        for n,rest in re.findall(r"^\[units\] miss (\S+) (.*?) / ",t,re.M):miss.setdefault(n,rest)
        jobs.append(dict(r=r,begun=begun,miss=miss,compiled=json.loads(r["units"]).get("build.units.compiled",0)))
jobs.sort(key=lambda j:j["r"]["from"]);again=collections.Counter()
for j in jobs:
    r=j["r"];before=set().union(*[set(k["begun"][:-3] if k["r"]["exit"] else k["begun"]) for k in jobs if k["r"]["to"]<r["from"]] or [set()]);names={n for n,_ in before};new=[n for n,v in j["begun"] if (n,v) not in before];old=[n for n in j["miss"] if n in names]
    print(f'{r["from"][11:16]} {r["id"]:34} {r["seconds"]:5} s exit {r["exit"]} begun {len(j["begun"])} new {len(new)} compiled {j["compiled"]} | missed although built before {len(old)}: {" ".join(old[:6])} | compiled beyond the new ones {j["compiled"]-len(new)}')
    again.update(old)
print("\nagain, most often:",again.most_common(15))
