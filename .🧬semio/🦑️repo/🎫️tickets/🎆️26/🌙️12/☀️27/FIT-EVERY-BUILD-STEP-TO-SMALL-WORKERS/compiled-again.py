"""🔁 Which crates are compiled anew although the same source was built before: reads the outputs and result lines of the carried component jobs that began after the macro repair (reading only). For each job: compiled and restored by the Mac's counter, the crates with a miss line, those where a chain begins (they differ in something that is not itself a missed crate of the job), and how many compiled units no line names. Then every crate missed in more than one job, with the parts it differed in. A component's own last crates are new by nature: they are marked `own`. usage: python3 -I compiled-again.py [<folder of the pool>] [<from, e.g. 2027-01-01T00:23>]"""
import collections,glob,json,os,re,sys
D=sys.argv[1] if len(sys.argv)>1 else os.path.expanduser("~/.local/share/semio/rce-logs/20261231");since=sys.argv[2] if len(sys.argv)>2 else "2027-01-01T00:23"
rows={}
for p in glob.glob(D+"/*.results.jsonl"):
    for line in open(p,encoding="utf8"):
        try:r=json.loads(line)
        except ValueError:continue
        if r.get("from","")>=since and isinstance(r.get("units"),str) and r["id"].startswith("play-"):rows[r["id"]]=r
often=collections.defaultdict(list)
for i,r in sorted(rows.items(),key=lambda x:x[1]["from"]):
    out=glob.glob(f"{D}/queue-*-{glob.escape(i)}.out")
    if not out:continue
    t=open(out[0],errors="replace").read();miss={}
    for n,rest in re.findall(r"^\[units\] miss (\S+) (.*?) / ",t,re.M):miss.setdefault(n,rest)
    begun=[n.replace("-","_") for n in re.findall(r"^\s+Compiling (\S+) v",t,re.M)]
    if len(begun)<50:continue
    u=json.loads(r["units"]);own=set(begun[-2:]);roots=[]
    for n,rest in miss.items():
        parts=[x for x in rest.partition("differs in ")[2].split(",") if x];fresh=[x for x in parts if not(x.startswith("extern:") and x[7:] in miss)]
        if fresh or not parts:roots.append((n,",".join(fresh) or rest[:80]))
        often[n].append((i,",".join(fresh)[:120] or "only through others"))
    c=u.get("build.units.compiled");print(f'{r["from"][11:16]} {i:34} {r["seconds"]:5} s exit {r["exit"]} compiled {c} own store {u.get("build.units.restored.local",0)} shared {u.get("build.units.restored.fleet",0)} | begun {len(begun)} missed {len(miss)} (own last {len(own&set(miss))}) unnamed {c-len(miss) if c is not None else "?"}')
    for n,why in roots:print("      begins at",n,"(own)" if n in own else "","<-",why[:170])
print("\nmissed in more than one job:")
for n,xs in sorted(often.items(),key=lambda x:-len(x[1])):
    if len(xs)>1:print(f"  {len(xs)}x {n}: {collections.Counter(w for _,w in xs).most_common(2)}")
