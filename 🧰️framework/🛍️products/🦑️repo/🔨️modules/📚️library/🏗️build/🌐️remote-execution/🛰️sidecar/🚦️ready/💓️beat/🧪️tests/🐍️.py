#!/usr/bin/env python3
"""🐍️ Independent oracle of the hang verdict of `../🟦️.ts`. It shares no code with it: it reads only the closed policy of the readiness schema, takes JSON lines `{beat, pid, nowMs}` on stdin and prints one JSON line `{verdict, part}` per case; with `--decide` it takes rows of `📋️wedged-publish.json` and prints `{action, notice}`.
usage: 🐍️.py < cases.jsonl
Python 3.9 compatible."""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
LIMIT=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]["hangMilliseconds"]
def number(value): return isinstance(value,(int,float)) and not isinstance(value,bool)
def judge(case):
    beat,pid,now=case["beat"],case["pid"],case["nowMs"]
    if not isinstance(beat,dict) or beat.get("version")!=1 or not number(beat.get("atMs")) or not number(beat.get("loopAgeMs")) or pid is None or beat.get("pid")!=pid:
        return {"verdict":"unproven","part":None}
    thread=max(0,now-beat["atMs"]); loop=max(0,beat["loopAgeMs"])+thread
    if thread>=LIMIT: return {"verdict":"hung","part":"thread"}
    if loop>=LIMIT: return {"verdict":"hung","part":"loop"}
    return {"verdict":"busy","part":None}
POLICY=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
def decide(row):
    """⚖️ The launcher's action for one row of `📋️wedged-publish.json`: a silent working record with a busy child is left alone until `wedgedPublishMilliseconds`, then restarted as wedged; a stopped thread is hung; a young child or a ready record waits."""
    silent=not row["ready"] and row["silentMs"]//POLICY["statusHeartbeatMilliseconds"]>=POLICY["silentBeatsMaximum"]
    if not silent or row["age"]<POLICY["silenceChildGraceMilliseconds"]: return {"action":"wait","notice":None}
    verdict=judge({"beat":{"version":1,"pid":1,"atMs":-row["heartbeat"],"loopAgeMs":row["loop"]},"pid":1,"nowMs":0})["verdict"]
    if verdict=="hung": return {"action":"restart","notice":"hung"}
    limit=POLICY["pressureWedgedPublishMilliseconds"] if row.get("pressure") else POLICY["wedgedPublishMilliseconds"]
    if row["silentMs"]>=limit: return {"action":"restart","notice":"wedged"}
    return {"action":"busy","notice":"busy"}
if __name__=="__main__":
    mode=decide if sys.argv[1:]==["--decide"] else judge
    for line in sys.stdin:
        if line.strip(): print(json.dumps(mode(json.loads(line))))
