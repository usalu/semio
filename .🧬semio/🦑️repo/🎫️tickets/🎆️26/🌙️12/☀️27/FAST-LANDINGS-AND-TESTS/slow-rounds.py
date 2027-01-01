#!/usr/bin/env python3
"""⏱️ slow-rounds.py <minutes> | --test: keeps the seconds of publish of the last six FINISHED rounds of g1-m15, m18 and m21 in `~/.local/share/semio/slow-rounds.json`, from their published records, every 10 s. The stages grow while a round runs, so the most seen counts, and it is kept when the length of the last round (`turnMs`) changes. `hub-calm.py` asks it at night. Asks no machine."""
import json,os,sys,time
R="/Users/Shared/semio-store/v1/origins/";F=os.path.expanduser("~/.local/share/semio/slow-rounds.json");M=("g1-m15","g1-m18","g1-m21")
def step(book,open_,look):
    """🔁️ One look at each machine: `open_` holds the round that runs, a finished one goes into the book; the first is never kept, since its beginning was not seen."""
    for m in M:
        a=look(m)
        if not a:continue
        turn,p=a.get("turnMs"),(a.get("stages") or {}).get("publish",0)/1000;o=open_.get(m)
        if o is None or o["turn"]!=turn:
            if o and o["whole"]:book[m]=(book.get(m) or [])[-5:]+[{"publish":o["most"]}]
            open_[m]={"turn":turn,"most":p,"whole":o is not None}
        else:o["most"]=max(o["most"],p)
    return book
def look(m):
    try:return json.load(open(R+m+"/activity.json",encoding="utf8"))
    except (OSError,ValueError):return None
def test():
    b,o={},{}
    for t,p in((1,5),(1,90),(2,0),(2,40),(2,70),(3,10),(3,20),(4,0)):step(b,o,lambda m:{"turnMs":t,"stages":{"publish":1000*p}} if m=="g1-m15" else None)
    assert b=={"g1-m15":[{"publish":70},{"publish":20}]},b;print("passes")
if __name__=="__main__":
    if sys.argv[1:]==["--test"]:sys.exit(test())
    b,o,end={},{},time.time()+60*float(sys.argv[1])
    while time.time()<end:
        step(b,o,look)
        with open(F+".n","w") as f:json.dump({"at":time.time(),"rounds":b},f)
        os.replace(F+".n",F);time.sleep(10)
