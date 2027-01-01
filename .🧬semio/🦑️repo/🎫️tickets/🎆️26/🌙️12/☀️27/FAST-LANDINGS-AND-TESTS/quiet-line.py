#!/usr/bin/env python3
"""🤫️ quiet-line.py [minutes, 30]: one line for each slow Mac over the last minutes: how fast the store answered it (its own book, median), how long its sync's rounds and their step publish took (median, number of rounds), and its queue at the beginning and the end. To see whether the rounds of m07, m10 and m15 get short by themselves while the hub is quiet (coordinating session, 1 January 2027, 12:12). From the records only.
@see arrival-lag.py, hub-calm.py"""
import importlib.util,json,os,sys,time
T=os.path.dirname(os.path.abspath(__file__))
def middle(v):v=sorted(v);return v[len(v)//2] if v else None
def rounds(rows,mac,since):
    """🔁️ Each round once: (seconds, publish seconds), and the queue first and last."""
    seen={};q=[]
    for x in rows:
        if x["mac"]==mac and x["at"]>=since:seen[(x.get("turnMs"),json.dumps(x.get("stages")))]=((x.get("turnMs") or 0)/1000,((x.get("stages") or {}).get("publish") or 0)/1000);q.append((x.get("waiting") or {}).get("checkout"))
    return list(seen.values()),(q[0],q[-1]) if q else (None,None)
def main(minutes):
    s=importlib.util.spec_from_file_location("h",T+"/hub-calm.py");h=importlib.util.module_from_spec(s);s.loader.exec_module(h);since=time.time()-60*minutes;rows=[json.loads(l) for l in open(T+"/🗑️generated/arrival-lag.jsonl",encoding="utf8") if l.strip()]
    print(time.strftime("%H:%M"),f"last {minutes:.0f} minutes | Mac | store ms | round s | publish s | rounds seen | queue from to")
    for m in("g1-m07","g1-m10","g1-m15","g1-m21","g1-m01","g1-m14"):
        r,q=rounds(rows,m,since)
        try:b=middle([v for _,v in h.book(m,minutes)])
        except Exception:b=None
        print(m,"-" if b is None else round(b),*[("-" if (x:=middle([y[i] for y in r])) is None else round(x)) for i in(0,1)],len(r),*q,sep=" | ")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:
        r=[{"mac":"a","at":t,"turnMs":d,"stages":{"publish":d/2},"waiting":{"checkout":q}} for t,d,q in((1,9000,5),(2,4000,4),(3,4000,3))];assert rounds(r,"a",2)==([(4,2)],(4,3)) and rounds(r,"b",0)==([],(None,None)) and middle([3,1,2])==2;print("all good")
    else:main(float(sys.argv[1]) if len(sys.argv)>1 else 30)
