"""🧮️ One row per finished run: minutes, units answered by a cache, units compiled (on the fleet, on this machine) and the test totals. Usage: python3 -I run-evaluation.py <lane> <run id> [<run id> …], from anywhere; read only."""
import collections,json,pathlib,re,sys,time

repo=next(p for p in pathlib.Path(__file__).resolve().parents if (p/"Cargo.toml").exists() and (p/".cache").exists())
events=repo/".cache/b/r/m/u/x"
clock=lambda ms:time.strftime("%H:%M",time.localtime(ms/1000))
def rows(name,first,last):
    out=[]
    for line in open(events/name,errors="replace"):
        if line.startswith("{"):
            row=json.loads(line)
            if first<=row["atMs"]<=last: out.append(row)
    return out

lane,*runs=sys.argv[1:]
for name in runs:
    folder=repo/".cache/f/runs"/name
    run=json.loads((folder/"run.json").read_text())
    first=run["startedAtMs"];last=run.get("finishedAtMs") or int(time.time()*1000)
    unit=rows(lane+".jsonl",first,last);offload=[r for r in rows("offload.jsonl",first,last) if r.get("lane")==lane]
    keys=lambda kind:{r.get("key") for r in unit if r["kind"]==kind}
    built=keys("publish");fleet={r.get("key") for r in offload if r["kind"]=="offload-run"}&built
    hits=keys("hit")|keys("remote-hit")
    done=max((r["atMs"] for r in unit if r["kind"]=="publish"),default=first)
    log=(folder/"output.log").read_text(errors="replace") if (folder/"output.log").exists() else ""
    tests=[sum(map(int,found)) for found in zip(*re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored",log))] or [0,0,0]
    print(f"{name}: {clock(first)}-{clock(last) if run.get('finishedAtMs') else 'running'} {(last-first)/60000:.1f} min, last unit after {(done-first)/60000:.1f} min, exit {run.get('exitCode')}")
    print(f"  hits {len(hits)} (local {len(keys('hit'))}, remote {len(keys('remote-hit'))}), compiled {len(built)} (fleet {len(fleet)}, here {len(built-fleet)}), tests {tests[0]} passed {tests[1]} failed {tests[2]} ignored")
    print("  offload declined",dict(collections.Counter(r.get("reason") for r in offload if r["kind"]=="offload-declined")),"fallback",dict(collections.Counter(r.get("reason") for r in offload if r["kind"]=="offload-local-fallback")))
