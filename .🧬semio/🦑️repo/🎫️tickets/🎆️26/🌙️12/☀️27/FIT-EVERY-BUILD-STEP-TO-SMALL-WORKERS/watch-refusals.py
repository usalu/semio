#!/usr/bin/env python3
"""🧾 How do waiting calls end on the machines, and which were probably refused by the rule of 31 December, 02:21 ("a call that cannot be served is told so")? No record says it, so it is inferred from the published lines (waiters.json, grants.json), read every 30 s, nothing asked of any machine. A call that is gone from the line counts as
  REFUSED?  it waited 30 minutes or more, and in no reading was as much grantable as its least need, and no new booking of its kind and size appeared;
  served    a new booking of the same operation appeared at that moment;
  ended     anything else: given up, cancelled, or the caller died.
Weak points: a line lists only the longest waiting calls (how many it has in all is kept); `grantable` is not exactly what the rule asks (what could come free at most); two like calls of one second are taken for one. Usage: watch-refusals.py <log.jsonl> <hours> | --sum <log.jsonl>"""
import collections,json,os,sys,time
B="/Users/Shared/semio-store/v1/origins/"
def read(o,n):
    try:return json.load(open(f"{B}{o}/{n}.json",encoding="utf8"))
    except (OSError,ValueError):return None
def booked(g):return next((v for v in g.values() if isinstance(v,list)),[]) if g else []
class Line:
    """One machine's line; `look` takes a reading and answers the calls that are gone since the last one."""
    def __init__(self):self.calls={};self.at=0;self.grants=[]
    def key(self,r,at):
        born=at/1000-r["waitingSeconds"]
        for k in self.calls:
            if k[:2]==(r["operation"],r["leastMegabytes"]) and abs(k[2]-born)<=3:return k
        return (r["operation"],r["leastMegabytes"],round(born))
    def look(self,w,grants):
        if w["atMs"]==self.at:return []
        gap=(w["atMs"]-self.at)/1000 if self.at else 0;now=w["atMs"]/1000;seen=set();new=[g for g in grants if g["ageSeconds"]<=gap+20];old=self.calls
        for r in w["longest"]:
            k=self.key(r,w["atMs"]);seen.add(k);c=old.setdefault(k,{"most":0,"readings":0,"first":now,"priority":r["priority"],"label":r.get("label"),"caller":r["callerAlive"]})
            c["most"]=max(c["most"],w["grantableMegabytes"]);c["readings"]+=1;c["waited"]=r["waitingSeconds"];c["reason"]=r["reason"];c["caller"]=r["callerAlive"]
        gone=[]
        for k in [k for k in old if k not in seen]:
            c=old.pop(k)
            if gap>300 or len(w["longest"])<w["count"] and c["waited"]<min((r["waitingSeconds"] for r in w["longest"]),default=0):continue
            how="served" if any(g["operation"]==k[0] for g in new) else "REFUSED?" if now-c["first"]>=1740 and c["waited"]>=1800 and c["most"]<k[1] else "ended"
            gone.append({"operation":k[0],"least":k[1],"waited":c["waited"],"watched":round(now-c["first"]),"most":c["most"],"reason":c["reason"],"priority":c["priority"],"label":c["label"],"caller":c["caller"],"how":how})
        self.at=w["atMs"];return gone
def total(path):
    r=[json.loads(l) for l in open(path,encoding="utf8")];calls=[x for x in r if "how" in x];print(len(calls),"calls left a line;",dict(collections.Counter(x["how"] for x in calls)))
    for o in sorted({x["machine"] for x in calls}):
        m=[x for x in calls if x["machine"]==o];print(f"  {o}: {dict(collections.Counter(x['how'] for x in m))}")
    for x in calls:
        if x["how"]=="REFUSED?":print("REFUSED?",time.strftime("%H:%M",time.localtime(x["at"])),x["machine"],x["operation"],x["label"] or "",x["priority"],"wanted",x["least"],"MB, at most grantable",x["most"],"waited",x["waited"]//60,"min","SMALL" if x["least"]<=1024 else "")
def test():
    l=Line();row=lambda wait,least=1024,op="command":{"operation":op,"leastMegabytes":least,"waitingSeconds":wait,"priority":"batch","reason":"memory","callerAlive":True}
    def look(minute,rows,free,grants=()):return l.look({"atMs":1000*(1e6+60*minute),"longest":rows,"count":len(rows),"grantableMegabytes":free},list(grants))
    assert look(0,[row(0),row(5,512),row(9,4096,"cargo")],300)==[]
    for m in range(1,31):assert look(m,[row(60*m),row(60*m+5,512),row(60*m+9,4096,"cargo")],600 if m==9 else 300)==[]
    a=look(31,[row(60*31+9,4096,"cargo")],300);assert sorted((x["least"],x["how"]) for x in a)==[(512,"ended"),(1024,"REFUSED?")],a
    b=look(32,[],300,[{"operation":"cargo","ageSeconds":10}]);assert [x["how"] for x in b]==["served"],b;print("passes")
def main():
    if sys.argv[1:]==["--test"]:return test()
    if sys.argv[1]=="--sum":return total(sys.argv[2])
    out=open(sys.argv[1],"a",encoding="utf8");end=time.time()+3600*float(sys.argv[2]);lines=collections.defaultdict(Line);out.write(json.dumps({"begun":time.time()})+"\n")
    while time.time()<end:
        for o in sorted(x for x in os.listdir(B) if x.startswith("g1-")):
            w=read(o,"waiters")
            if not w or time.time()*1000-w["atMs"]>9e5:continue
            for x in lines[o].look(w,booked(read(o,"grants"))):out.write(json.dumps({"at":round(time.time()),"machine":o,**x},ensure_ascii=False)+"\n")
        out.flush();time.sleep(30)
if __name__=="__main__":main()
