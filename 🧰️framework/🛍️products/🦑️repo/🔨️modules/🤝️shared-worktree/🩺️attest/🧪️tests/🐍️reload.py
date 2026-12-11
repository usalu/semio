"""Independent Python model of the reload coalescing of the attester: the code must have stayed unchanged for the quiet time or have differed for the defer limit, the process must have run for the minimum interval, and the check that passes in the tick of the quiet moment lets the next tick restart.
Shares no code with the TypeScript module; reads the fixture on stdin and writes the reload second of each case."""
import json,sys

def reload_at(case,step,horizon):
    policy=case["policy"];quiet=policy["quietSeconds"];minimum=policy["minimumIntervalSeconds"];defer=policy["maximumDeferSeconds"]
    edits=sorted(case["editsAtSeconds"]);since=first=None;version=0;checked=None
    for second in range(0,horizon+1,step):
        now=len([edit for edit in edits if edit<=second])
        if now==0: since=first=None
        elif now!=version or since is None:
            first=second if since is None else first
            since=second;checked=None
        version=now
        if since is None: continue
        if checked==version and second>=min(since+quiet,first+defer) and second>=minimum: return second
        if second>=min(since+quiet,first+defer) and checked is None: checked=version
    return None

if __name__=="__main__":
    fixture=json.load(sys.stdin)
    if len(sys.argv)>1: json.dump([c["sweeping"] and c["dueSeconds"]<c["limitSeconds"] for c in fixture["sweepDeferral"]],sys.stdout); sys.exit(0)
    json.dump([reload_at(case,fixture["stepSeconds"],fixture["horizonSeconds"]) for case in fixture["cases"]],sys.stdout)
