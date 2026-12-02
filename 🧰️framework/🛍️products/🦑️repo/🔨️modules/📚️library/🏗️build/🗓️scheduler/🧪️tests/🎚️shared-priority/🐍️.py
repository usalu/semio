#!/usr/bin/env python3
"""🐍️ Independent oracle of the shared priority model: it reads only the `priorityOrder` table of the host-capacity schema and prints, for every fixture case, the service order of the waiters (a grow request that does not retain its reservation ranks two places behind, then arrival, then id) and the scheduler rank of every class (higher serves first).
usage: 🐍️.py <fixture.json>   print {"orders": {id: [waiter ids]}, "ranks": {class: n}}
Python 3.9 compatible."""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
SCHEMA=os.path.join(HERE,*[".."]*8,"🔨️modules","🏃️process","🏗️build","🌡️host-capacity","🧬️schema","🔣️.json")
ORDER=json.load(open(SCHEMA,encoding="utf8"))["definitions"]["Protocol"]["const"]["priorityOrder"]
def service(waiters):
    return [w["id"] for w in sorted(waiters,key=lambda w:((2 if w.get("grow") else 0)+ORDER[w["priority"]]-1,w["arrival"],w["id"]))]
if __name__=="__main__":
    fixture=json.load(open(sys.argv[1],encoding="utf8"))
    print(json.dumps({"orders":{o["id"]:service(o["waiters"]) for o in fixture["orders"]},"ranks":{c:-ORDER[c] for c in fixture["classes"]}}))
