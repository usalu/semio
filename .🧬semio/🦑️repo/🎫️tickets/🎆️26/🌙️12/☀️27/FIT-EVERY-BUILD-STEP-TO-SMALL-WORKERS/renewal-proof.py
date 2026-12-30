#!/usr/bin/env python3
"""🧾️ Proof that a machine renewed its tools, from the fleet store only (files on the hub). Usage: renewal-proof.py before|after [landing time 2026-12-30T10:45] [machine...], default g1-m10 g1-m15.
before: neither machine publishes a promotion failure younger than 2 hours. Whether live parses is asked apart: `repo capacity status` names the last renewal of this Mac.
after: (a) promoted.json says behindSinceMs null, written and promoted after the landing; (b) no promotion-failure.json, or one older than the landing; (c) in-effect.py is a hint only, run it apart."""
import json,os,sys,time
mode=sys.argv[1];rest=sys.argv[2:];landing=None
if rest and "T" in rest[0]: landing=time.mktime(time.strptime(rest.pop(0),"%Y-%m-%dT%H:%M"))
if mode=="after" and landing is None: sys.exit("after needs the landing time")
now=time.time();clock=lambda s:time.strftime("%d %b %H:%M:%S",time.localtime(s));failed=0
def load(name,file):
    path=f"/Users/Shared/semio-store/v1/origins/{name}/{file}"
    try: return json.load(open(path))
    except FileNotFoundError: return None
    except ValueError: return "unreadable"
for name in rest or ["g1-m10","g1-m15"]:
    host=load(name,"host.json");print(f"== {name}: last sign {round(now-host['atMs']/1000) if isinstance(host,dict) else '?'} s ago, read {clock(now)}")
    fault=load(name,"promotion-failure.json");promoted=load(name,"promoted.json")
    if isinstance(fault,dict):
        at=fault["updatedMs"]/1000;text=next((line for line in reversed(fault.get("lines",[])) if "not promoted" in line.lower() or "deferred" in line),(fault.get("lines") or [""])[-1]);bad=at>(landing if mode=="after" else now-7200);failed|=bad
        print(f"  {'NO ' if bad else 'yes'} promotion-failure.json of {clock(at)}{' (older than the limit)' if not bad else ''}: {text[:220]}")
    elif fault is None: print("  yes no promotion-failure.json")
    else: print("  ?   promotion-failure.json cannot be read");failed=1
    serving=load(name,"serving.json");verdict=serving.get("verdict") if isinstance(serving,dict) else None
    if verdict: print(f"      serves test jobs with: {verdict.get('reason')}, written {clock((serving.get('updatedMs') or serving.get('atMs') or 0)/1000)}: {str(verdict.get('en'))[:420]}")
    if mode=="before": print("      promoted.json",json.dumps(promoted)[:200] if promoted else "not there yet (comes with old-tools-finding-stage)");continue
    if not isinstance(promoted,dict): print("  NO  promoted.json",promoted or "missing");failed=1;continue
    good=promoted["behindSinceMs"] is None and promoted["promotedAtMs"]/1000>landing and promoted["updatedMs"]/1000>landing;failed|=not good
    print(f"  {'yes' if good else 'NO '} promoted {clock(promoted['promotedAtMs']/1000)}, behind since {'nothing' if promoted['behindSinceMs'] is None else clock(promoted['behindSinceMs']/1000)}, written {clock(promoted['updatedMs']/1000)}, version {promoted['digest'][:12]}")
print("ALL AS WANTED" if not failed else "NOT YET, see NO above");sys.exit(bool(failed))
