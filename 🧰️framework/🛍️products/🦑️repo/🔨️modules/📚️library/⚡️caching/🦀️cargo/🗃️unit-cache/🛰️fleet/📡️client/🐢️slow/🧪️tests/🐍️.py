"""🐍️ Independent model of the waits of a unit lookup on a slow server, checked against the same vectors as the TypeScript implementation."""
import json
import math
import pathlib

here = pathlib.Path(__file__).parent
vectors = json.loads((here / "🔣️.json").read_text(encoding="utf-8"))
policy = json.loads((here.parents[2] / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
lookup, floor = policy["lookup"], policy["timeouts"]["lookupMilliseconds"]


def rounded(value):
    return math.floor(value + 0.5)


def budget(cost):
    if cost is None:
        return lookup["unknownMilliseconds"]
    return sorted([floor, rounded(cost * lookup["costShare"]), lookup["ceilingMilliseconds"]])[1]


for case in vectors["budget"]:
    assert budget(case["costMs"]) == case["milliseconds"], case
for case in vectors["spread"]:
    assert rounded(case["milliseconds"] * (0.5 + case["random"])) == case["spread"], case
for case in vectors["turns"]:
    assert lookup["slowConcurrent" if case["slow"] else "concurrent"] == case["turns"], case
for case in vectors["slowServer"]:
    answered = case["delayMs"] is not None and case["delayMs"] < budget(case["costMs"])
    assert answered == case["answered"], case
    assert case["state"] == ("ok" if answered or case["healthy"] else "down"), case
for row in vectors["parallel"]["rows"]:
    assert vectors["parallel"]["asked"] <= lookup["slowConcurrent" if row["slow"] else "concurrent"], row
    assert row["hits"] == (vectors["parallel"]["asked"] if row["delayMs"] < budget(vectors["parallel"]["costMs"]) else 0), row
for row in vectors["restore"]["rows"]:
    batches = math.ceil(vectors["restore"]["blobs"] / policy["limits"]["maximumDownloadConcurrency"])
    assert row["downloaded"] == (row["delayMs"] is not None and row["delayMs"] * (1 + batches) < budget(row["costMs"])), row
def silence(row, rule, units, jobs, wait, compile_):
    witness, after = lookup["ceilingMilliseconds"], lookup["silentAfter"]
    pauses, forget = lookup["silentPauseMilliseconds"], lookup["slowForgetMilliseconds"]
    state={'run':[], 'episode':None, 'probe':False, 'witnessed':False}
    def fresh(now):
        if not state['run'] or now-state['run'][-1]>=forget:
            state['run'],state['witnessed']=[],False
        return state['run']
    def admit(now):
        e=state['episode']
        if not rule: return (False,False)
        if e is not None:
            step,until=e
            if now<until: return (True,False)
            if state['probe']: return (True,False)
            state['probe']=True; return (False,True)
        if fresh(now) and not state['witnessed'] and not state['probe']:
            state['probe']=True; return (False,True)
        return (False,False)
    workers=[[0,None] for _ in range(jobs)]; started=waited=skipped=0; found=None
    while True:
        open_=[(w[0],i) for i,w in enumerate(workers) if w[1] is not None or started<units]
        if not open_: break
        w=workers[min(open_)[1]]; now=w[0]
        if w[1] is not None:
            probe,ok=w[1]; w[1]=None
            if probe: state['probe']=False
            if ok:
                state['run']=[]; state['witnessed']=False; state['episode']=None
                if found is None: found=now
            else:
                times=fresh(now); closed=state['episode'] is None
                witnessed=probe or state['witnessed']
                if (witnessed and len(times)+1>=after) if closed else probe:
                    step=0 if closed else min(state['episode'][0]+1,len(pauses)-1)
                    state['episode']=(step,now+pauses[step]); state['run'],state['witnessed']=[],False
                elif closed:
                    state['run'],state['witnessed']=times+[now],witnessed
            w[0]+=compile_; continue
        started+=1; skip,probe=admit(now)
        if skip: skipped+=1; w[0]+=compile_; continue
        limit=witness if probe else wait
        delay=row['delayMs'] if row['backAtMs'] is None or now>=row['backAtMs'] else None
        ok=delay is not None and delay<limit
        spent=delay if ok else limit
        w[1]=(probe,ok); waited+=spent; w[0]+=spent
    return {'waitedSeconds':waited//1000,'skipped':skipped,'foundSeconds':None if found is None else found//1000}
figures = vectors["silence"]
for row in figures["rows"]:
    jobs = row.get("jobs", figures["jobs"])
    got = silence(row, True, figures["units"], jobs, row["waitMs"], figures["compileMs"])
    assert got == {name: row[name] for name in got}, (row["id"], got)
    assert silence(row, False, figures["units"], jobs, row["waitMs"], figures["compileMs"])["waitedSeconds"] == row["waitedSecondsWithout"], row["id"]
assert lookup["silentPauseMilliseconds"][0] >= lookup["ceilingMilliseconds"]
for case in vectors["answers"]:
    assert case["outcome"] == ("unanswered" if case["status"] in (429, 503) else "miss"), case
print("ok")
