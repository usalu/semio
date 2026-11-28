#!/usr/bin/env python3
"""🐍️ Independent oracle of the hang verdict of `../🟦️.ts`. It shares no code with it: it reads only the closed policy of the readiness schema, takes JSON lines `{beat, pid, nowMs}` on stdin and prints one JSON line `{verdict, part}` per case.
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
if __name__=="__main__":
    for line in sys.stdin:
        if line.strip(): print(json.dumps(judge(json.loads(line))))
