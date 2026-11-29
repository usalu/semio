"""🪢️ Independent model of the order of waiting requests when a running plan asks to grow: a growth that retains its reservation takes the best class and the earliest time of its first queue and of the new requests of its own process and goes before them; every other waiter orders by class and arrival."""
import json,os,sys
fixture=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🧫️fixtures","🔣️.json"),encoding="utf8"))
cls={"interactive":0,"batch":1,"lent":4}
def rank(w): return (2 if w.get("grow") and not w.get("retain") else 0)+cls[w["priority"]]
def order(ws):
    keys={}
    for w in ws:
        mine=[o for o in ws if o is not w and o["pid"]==w["pid"] and not o.get("grow")] if w.get("grow") and w.get("retain") else []
        arrival=min([w.get("queuedSince",w["arrived"]) if w.get("grow") and w.get("retain") else w["arrived"],w["arrived"]]+[o["arrived"] for o in mine])-(1 if mine else 0)
        keys[w["id"]]=(min([rank(w)]+[rank(o) for o in mine]),arrival,w["id"])
    return [w["id"] for w in sorted(ws,key=lambda w:keys[w["id"]])]
print(json.dumps({c["name"]:order(c["waiters"]) for c in fixture["cases"]}))
