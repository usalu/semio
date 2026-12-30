# independent model of rule-2.md: table cases in every arrival order (sampled above 720), then the five properties on random small worlds
# written=False is the proposed reading: old = first occurrence of the content at or before the hlc in `over`; written=True is rule-2.md: an `over` the machine does not know means "all before"
import json,random,sys
def origin(h):return h.split("-")[2]
def key(e):return e["hlc"]
def short(c):return c[:16]
def old(e,first,known,written):
    at=first.get(short(e["sha256"]));over=e["over"]
    if at is None:return False
    if over is None or written and over not in known:return True
    return at<=over
def counts(e,head,first,known,written):
    return head is None or e["over"]==head["hlc"] or e.get("answer",False) or e["sha256"]==head["sha256"] or e["operation"]!="put" or not old(e,first,known,written)
def note(first,e,policy):
    if e["sha256"] is None:return
    c=short(e["sha256"]);at=min(first.pop(c,e["hlc"]),e["hlc"]);first[c]=at
    while len(first)>policy["contents"]:del first[next(iter(first))]
def line(events,policy,written,first=None,head=None,known=(),done=()):
    first=dict(first or {});known=set(known);rows=list(done)
    for e in sorted(events,key=key):
        ok=counts(e,head,first,known,written);rows.append((e,ok))
        if ok:head=e
        note(first,e,policy);known.add(e["hlc"])
    return head,rows
def entry(events,policy,written):
    head,rows=line(events,policy,written)
    if head is None:return None
    before=[r for r in rows if r[0]["hlc"]<head["hlc"]];after=[r for r in rows if r[0]["hlc"]>head["hlc"]]
    past=before[-policy["past"]:];older=before[:len(before)-len(past)];first={}
    for e,_ in older:note(first,e,policy)
    return {"contents":first,"window":past+[(head,True)]+after,"cut":bool(older)}
def judge(known_events,policy,written,shot):
    """one path: (head, rows) from the events a machine has, `shot` the manifest entry it started from"""
    if shot is None:return line(known_events,policy,written)
    have={e["hlc"] for e,_ in shot["window"]};late=[e for e in known_events if e["hlc"] not in have]
    if shot["cut"]:late=[e for e in late if e["hlc"]>shot["window"][0][0]["hlc"]]
    else:return line([e for e,_ in shot["window"]]+late,policy,written)
    start=min((e["hlc"] for e in late),default="~");done=[r for r in shot["window"] if r[0]["hlc"]<start];first=dict(shot["contents"]);head=None
    for e,ok in done:
        note(first,e,policy)
        if ok:head=e
    return line([e for e,_ in shot["window"] if e["hlc"]>=start]+late,policy,written,first,head,[e["hlc"] for e,_ in done],done)
def question(machine,head,rows,own,took,settled=()):
    """own: the last event of the machine on this path by its own journal"""
    if own is None or head is None or own["hlc"]==head["hlc"] or own["sha256"]==head["sha256"] or own["hlc"] in settled:return None
    if any(t["machine"]==machine and t["over"]>own["hlc"] for t in took):return None
    at={e["hlc"]:i for i,(e,_) in enumerate(rows)}
    if own["hlc"] in at and rows[at[own["hlc"]]][1]:
        same={e["hlc"] for e,ok in rows if ok and e["sha256"]==own["sha256"] and e["hlc"]>own["hlc"]}|{own["hlc"]}
        if any(ok and e["over"] in same for e,ok in rows[at[own["hlc"]]+1:]):return None
    return (own["hlc"],head["hlc"])
def split(events):
    paths={}
    for e in events:paths.setdefault(e["path"],[]).append(e)
    return paths
def view(machine,arrived,folded,policy,written,took,mine,settled):
    heads={};held=[];questions=[];seen=set()
    shots={p:entry(ev,policy,written) for p,ev in split(folded).items()}
    for path,events in split(folded+arrived).items():
        head,rows=judge([e for e in events if e in arrived] if path in shots else events,policy,written,shots.get(path))
        heads[path]=head and head["hlc"];held+=[e["hlc"] for e,ok in rows if not ok];seen|={e["hlc"] for e,_ in rows}
        owned=[e for e in mine if e["path"]==path and e in folded+arrived]
        q=question(machine,head,rows,max(owned,key=key) if owned else None,[t for t in took if t["path"]==path],settled)
        if q:questions.append((path,)+q)
    return heads,sorted(held),sorted(questions),seen
def queues(events):return [sorted((e for e in events if origin(e["hlc"])==o),key=key) for o in sorted({origin(e["hlc"]) for e in events})]
def arrivals(groups,rng,limit):
    total=1;n=0
    for g in groups:
        for i in range(1,len(g)+1):
            n+=1;total=total*n//i
    if total<=limit:
        def walk(rest):
            if not any(rest):yield [];return
            for i,q in enumerate(rest):
                if q:
                    for more in walk(rest[:i]+[q[1:]]+rest[i+1:]):yield [q[0]]+more
        yield from walk(groups);return
    for _ in range(limit):
        rest=[list(g) for g in groups];out=[]
        while any(rest):
            pick=rng.choices(range(len(rest)),[len(g) for g in rest])[0];out.append(rest[pick].pop(0))
        yield out
def table(path,written):
    data=json.load(open(path,encoding="utf-8"));policy=data["policy"];rng=random.Random(1);bad=[];count=0
    for case in data["cases"]:
        want=case["expect"];shot=case.get("snapshot")
        for machine in case["machines"]:
            folded=[e for e in case["events"] if shot and machine in shot["machines"] and e["hlc"] in shot["folds"]]
            rest=[e for e in case["events"] if e not in folded];mine=[e for e in case["events"] if origin(e["hlc"])==machine]
            asked=sorted((q["path"],q["mine"],q["theirs"]) for q in want["questions"] if q["machine"]==machine)
            for order in arrivals(queues(rest),rng,720 if len(rest)<20 else 20):
                count+=1;heads,held,questions,seen=view(machine,order,folded,policy,written,case["took"],mine,case["settled"] if folded else [])
                expected=(want["heads"],sorted(h for h in want["held"] if h in seen),asked)
                if (heads,held,questions)!=expected:bad.append((case["name"],machine,(heads,held,questions),expected));break
    for row in bad:print("FAIL",row)
    print("table",("(as written)" if written else "(proposed)")+":",len(data["cases"]),"cases",count,"arrival orders",len(bad),"failures");return not bad
def world(seed):
    rng=random.Random(seed);machines="abcd"[:rng.randint(2,4)];paths=["f","g"][:rng.randint(1,2)];events=[];knows={}
    policy={"past":rng.choice([2,3,16]),"contents":256}
    for at in range(1,rng.randint(2,8)+1):
        m=rng.choice(machines);p=rng.choice(paths);head=line([e for e in events if e["path"]==p],policy,False)[0]
        if rng.random()<0.4:knows[(m,p)]=head
        over=knows.get((m,p))
        gone=over is not None and rng.random()<0.15
        e={"hlc":f"{at:013d}-000000-{m}","operation":"delete" if gone else "put","path":p,"sha256":None if gone else rng.choice("ABCD"),"over":over and over["hlc"]}
        if over and e["sha256"]==over["sha256"]:continue
        events.append(e);knows[(m,p)]=e
    return machines,events,policy
def cold(events,rng):
    folded=[]
    for g in queues(events):folded+=g[:rng.randint(0,len(g))]
    return folded
def property1(events,policy,rng,machines,written):
    want={p:(h["hlc"],sorted(e["hlc"] for e,ok in rows if not ok)) for p,ev in split(events).items() for h,rows in [line(ev,policy,written)]}
    for _ in range(6):
        folded=cold(events,rng);shots={p:entry(ev,policy,written) for p,ev in split(folded).items()}
        rest=[e for e in events if e not in folded]
        for order in arrivals(queues(rest),rng,6):
            for p,(head,held) in want.items():
                shot=shots.get(p);late=[e for e in order if e["path"]==p]
                if shot and shot["cut"] and any(e["hlc"]<shot["window"][0][0]["hlc"] for e in late):continue
                got,rows=judge(late,policy,written,shot);window={e["hlc"] for e,_ in rows}
                if got["hlc"]!=head or sorted(e["hlc"] for e,ok in rows if not ok)!=[h for h in held if h in window]:
                    return f"path {p}: a cold machine that folded {[e['hlc'][-10:] for e in folded]} has head {got['hlc'][-10:]}, full journals {head[-10:]}"
def property2(events,policy,rng,machines,written):
    for p,ev in split(events).items():
        head,rows=line(ev,policy,written)
        for m in machines:
            own=max((e for e in ev if origin(e["hlc"])==m),key=key,default=None)
            if own is None or own["sha256"]==head["sha256"]:continue
            if not any(e["over"]==own["hlc"] and ok for e,ok in rows) and question(m,head,rows,own,[]) is None:
                if not any(ok and e["sha256"]==own["sha256"] and e["hlc"]>own["hlc"] and any(k and n["over"]==e["hlc"] for n,k in rows) for e,ok in rows):return f"{m} loses {own['hlc'][-10:]} on {p} without a question"
def property3(events,policy,rng,machines,written):
    for p,ev in split(events).items():
        head=None;first={};known=set()
        for e,ok in line(ev,policy,written)[1]:
            if ok and head and e["operation"]=="put" and not e.get("answer") and e["over"]!=head["hlc"] and e["sha256"]!=head["sha256"] and old(e,first,known,written):return f"old content {e['hlc'][-10:]} became head of {p}"
            if ok:head=e
            note(first,e,policy);known.add(e["hlc"])
def saw(events,writer):
    """the contents on the chain of versions `writer` was written over"""
    by={e["hlc"]:e for e in events};at=by.get(writer["over"]);found=set()
    while at:found.add(at["sha256"]);at=by.get(at["over"])
    return found
def kind(events,head,late):
    """which accepted exception of rule-2.md lets `late` take back `head`; 4 is none of them"""
    over=head["over"]
    if over is not None and late["hlc"]>over:return 1 if head["sha256"] in saw(events,head) else 3
    if over is None and late["over"] is None and late["sha256"]==head["sha256"]:return 2
    return 4
def takebacks(events,policy,rng,written):
    for p,ev in split(events).items():
        lasting={e["hlc"] for e,ok in line(ev,policy,written)[1] if not ok}
        for order in arrivals(queues(ev),rng,24):
            known=[]
            for late in order:
                if known:
                    head=line(known,policy,written)[0]
                    if late["hlc"]<head["hlc"] and any(e is head and not ok for e,ok in line(known+[late],policy,written)[1]):
                        yield (kind(ev,head,late) if head["hlc"] in lasting else "passing"),p,head,late
                known.append(late)
def property4(events,policy,rng,machines,written):
    for found,p,head,late in takebacks(events,policy,rng,written):
        if found==4:return f"late {late['hlc'][-10:]} takes back {head['hlc'][-10:]} of {p}: a fourth kind"
def property5(events,policy,rng,machines,written):
    events=list(events);took=[];at=1000
    for step in range(200):
        opened=[]
        for p,ev in split(events).items():
            head,rows=line(ev,policy,written)
            for m in machines:
                own=max((e for e in ev if origin(e["hlc"])==m),key=key,default=None)
                if question(m,head,rows,own,[t for t in took if t["path"]==p]):opened.append((m,p,head,own))
        if not opened:return None
        for m,p,head,own in rng.sample(opened,min(len(opened),2 if rng.random()<0.3 else 1)):
            at+=1
            if rng.random()<0.5:took.append({"machine":m,"path":p,"over":f"{at:013d}-000000-{origin(head['hlc'])}"})
            else:events.append({"hlc":f"{at:013d}-000000-{m}","operation":own["operation"],"path":p,"sha256":own["sha256"],"over":head["hlc"],"answer":True})
    return "200 answers and still a question"
def smallest(fails,events):
    again=True
    while again:
        again=False
        for e in list(events):
            fewer=[x for x in events if x is not e]
            if fewer and not any(x["over"]==e["hlc"] for x in fewer) and fails(fewer):events=fewer;again=True;break
    return events
def properties(seeds,written):
    good=True;met={}
    for check in (property1,property2,property3,property4,property5):
        found=[]
        for seed in range(seeds):
            machines,events,policy=world(seed)
            fails=lambda ev:check(ev,policy,random.Random(7),machines,written)
            if fails(events):
                least=smallest(fails,events);found.append((len(least),seed,least,policy,fails(least)))
            if check is property4:
                for found_kind,*_ in takebacks(events,policy,random.Random(7),written):met[str(found_kind)]=met.get(str(found_kind),0)+1
        print(check.__name__,f"seeds 0..{seeds-1}:",len(found),"failing")
        if found:
            _,seed,least,policy,why=min(found,key=lambda f:(f[0],f[1]));good=False
            print("  smallest, seed",seed,"past",policy["past"],why)
            for e in least:print("   ",e["hlc"][-10:],e["path"],e["operation"],e["sha256"],"over",e["over"] and e["over"][-10:])
    print("late takebacks of a head, by kind:",dict(sorted(met.items())))
    return good
good=True
for written in (False,True):
    good=table(sys.argv[1],written) and good
    good=properties(int(sys.argv[2]),written) and good
sys.exit(0 if good else 1)
