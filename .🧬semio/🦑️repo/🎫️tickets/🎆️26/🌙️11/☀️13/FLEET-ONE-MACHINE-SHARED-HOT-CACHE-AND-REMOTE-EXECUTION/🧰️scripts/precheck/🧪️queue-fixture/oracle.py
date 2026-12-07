"""🔮 Independent pure-Python oracle of the queue simulation for the fixture: same-length line documents merge per line, a file absent from the state is an add. usage: oracle.py ORDER... prints `<id> OK` or `<id> <reason list>` like conflicts.py."""
import json,os,sys
H=os.path.dirname(os.path.abspath(__file__))
rd=lambda f:open(f).read() if os.path.exists(f) else None
state={};owner={}
for st in sys.argv[1:]:
    d=json.load(open("%s/%s/stage.json"%(H,st)));bad=[];put={}
    for p,h in d["bases"].items():
        t=rd("%s/%s/tree/%s"%(H,st,p));c=state[p] if p in state else rd("%s/live/%s"%(H,p));w=owner.get(p);lab=p.split("/")[-2]
        at="" if w is None else "@"+w
        if h is None:
            if c is None or c==t:put[p]=t
            else:bad.append("chain-add-add:%s%s"%(lab,at) if w else "new-exists:"+lab)
            continue
        b=rd("%s/%s/base/%s"%(H,st,h))
        if c==b:put[p]=t;continue
        m=[]
        for x,y,z in zip(b.splitlines(),t.splitlines(),c.splitlines()):
            if y==z or x==z:m.append(y)
            elif x==y:m.append(z)
            else:m=None;break
        if m is None:bad.append("chain-conflict:%s%s"%(lab,at) if w else "conflict:"+lab)
        else:put[p]="\n".join(m)+"\n"
    for p,t in put.items():state[p]=t;owner[p]=st
    print(st,"OK" if not bad else bad)
