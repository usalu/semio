#!/usr/bin/env python3
"""⏮️ live-of-a-minute.py <corpus.json> <out folder>: for every set of the corpus the difference between live now and live in the moment before that set left, read from the journals: path to sum, or null where the path was not there. Paths without a later event are live's of today. With it a check is run against what the others really had (real-sets.ts).
@see morning-sets-2027-01-01.json"""
import glob,json,os,sys
R="/Users/Shared/semio-store/v1/origins/"
def before(events,at,own):
    """🕰️ events: (ms, n, sum or None, base, set) of one path in order; what it held just before `at`, without the set itself."""
    late=[e for e in events if e[0]>=at or e[4]==own];early=[e for e in events if e not in late]
    if not late:return False,None
    return True,(early[-1][2] if early else late[0][3])
def main(corpus,out):
    c=json.load(open(corpus,encoding="utf8"))["cases"];os.makedirs(out,exist_ok=True);first=min(int(x["set"]) for x in c);by={}
    for f in glob.glob(R+"*/segments/*.jsonl"):
        if "/._" in f:continue
        for l in open(f,encoding="utf8"):
            try:e=json.loads(l)
            except ValueError:continue
            t,n,_=e["hlc"].split("-",2)
            by.setdefault(e["path"],[]).append((int(t),int(n),e.get("sha256") if e["operation"]=="put" else None,e.get("base"),((e.get("set") or {}).get("id") or "").split("-")[0]))
    by={p:sorted(v,key=lambda x:x[:2]) for p,v in by.items() if max(x[0] for x in v)>=first}
    for x in c:
        over={}
        for p,v in by.items():
            hit,h=before(v,int(x["set"]),x["set"])
            if hit:over[p]=h
        json.dump(over,open(f"{out}/{x['name']}.json","w",encoding="utf8"),ensure_ascii=False);print(x["name"],len(over),"paths stood differently then")
def test():
    e=[(1,0,"a",None,""),(5,0,"b","a","S"),(9,0,"c","b","")]
    assert before(e,5,"S")==(True,"a") and before(e[2:],5,"S")==(True,"b") and before(e[:1],5,"S")==(False,None) and before([(7,0,"n",None,"")],5,"S")==(True,None);print("all good")
if __name__=="__main__":test() if sys.argv[1:]==["test"] else main(*sys.argv[1:])
