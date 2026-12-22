"""🫳️ Independent Python oracle of the holder lending rule: when the holder of a capacity grant lends its reservation (its whole process tree waits in declared waits) and when it takes it back. The rule is stated here as a table over the facts (never as the nested conditions of the implementations) and the tree walk is an iterative post-order over the child table. Run `python3 -I 🐍️.py --write` to regenerate the stored vectors that the TypeScript and the Rust implementations are compared with, `--check` to see whether they are current.
@see ../../../🎫️gate/🟦️.ts
@see ../../../🎫️gate/🫳️holder-lend/🦀️.rs"""
import importlib.util
from pathlib import Path
import itertools,json,os,random,sys

HERE=os.path.dirname(os.path.abspath(__file__))
TARGET=os.path.join(HERE,"..","🧫️fixtures","🔣️.json")
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)
LEND_AFTER=30000

def episode(own,tree_since,at):
    return max(own,max(1,at-tree_since) if tree_since>0 else 0)

def action(f):
    if f["rebuildBooked"]:return "keep"
    ep=episode(f["own"],f["treeSince"],f["at"]);waits=f["treeSince"]>0
    if f["lent"]:
        if ep==0:return "resume"
        if waits:return "keep"
        return "resume" if (f["retained"] or not f["childless"]) else "keep"
    if min(ep,f["sinceMs"])<f["lendAfterMs"]:return "keep"
    if waits:return "lend"
    return "lend" if (not f["retained"] and f["childless"]) else "keep"

def tree_waits(children,root,markers):
    kids=lambda pid:children.get(pid,[])
    if not kids(root):return 0
    best=None
    stack=[(root,-1)];result={}
    order=[]
    while stack:
        pid,depth=stack.pop()
        if depth>64:result[pid]=0;continue
        order.append((pid,depth));
        for k in kids(pid):stack.append((k,depth+1))
    for pid,depth in reversed(order):
        if depth>64:result[pid]=0;continue
        if pid==root:continue
        own=markers.get(pid);ks=kids(pid)
        if not ks:result[pid]=own if own is not None else 0;continue
        values=[result.get(k,0) for k in ks]
        result[pid]=0 if 0 in values else min(values+([own] if own is not None else []))
    values=[result.get(k,0) for k in kids(root)]
    return 0 if 0 in values else min(values)

def fact(lent=False,retained=False,childless=False,own=0,treeSince=0,at=1000000,sinceMs=60000,rebuildBooked=False):
    return {"lent":lent,"retained":retained,"childless":childless,"own":own,"treeSince":treeSince,"at":at,"sinceMs":sinceMs,"lendAfterMs":LEND_AFTER,"rebuildBooked":rebuildBooked}

def rules():
    rows=[]
    at=1000000
    for lent,retained,childless,rebuild in itertools.product([False,True],repeat=4):
        for own,tree,since in itertools.product([0,5000,40000],[0,at-5000,at-40000],[5000,60000]):
            f=fact(lent,retained,childless,own,tree,at,since,rebuild)
            rows.append({"facts":f,"expect":action(f)})
    return rows

def trees(rng):
    hand=[
     ("a holder without children is not decided here",{},100,{},0),
     ("one child that waits",{100:[200]},100,{200:50},50),
     ("one child that does not wait",{100:[200]},100,{},0),
     ("a wrapper that only awaits its waiting child counts through the child",{100:[200],200:[300]},100,{300:70},70),
     ("a wrapper that waits itself and has a waiting child takes the earliest",{100:[200],200:[300]},100,{200:40,300:70},40),
     ("a wrapper with a running child does not wait",{100:[200],200:[300,301]},100,{300:70},0),
     ("two waiting children take the earliest wait",{100:[200,201]},100,{200:90,201:60},60),
     ("one waiting child and one running child",{100:[200,201]},100,{200:90},0),
     ("the marker of an unrelated process is ignored",{100:[200]},100,{999:10},0),
     ("a tree deeper than 64 levels is never lent",{**{i:[i+1] for i in range(100,200)}},100,{200:5},0),
     ("a tree of 60 levels whose leaf waits",{**{i:[i+1] for i in range(100,160)}},100,{160:7},7),
    ]
    rows=[{"name":n,"children":{str(k):v for k,v in c.items()},"root":r,"markers":{str(k):v for k,v in m.items()},"expect":e} for n,c,r,m,e in hand]
    for index in range(300):
        nodes=list(range(101,101+rng.choice([1,2,4,8,16])));children={};parents=[100]
        for n in nodes:
            p=rng.choice(parents);children.setdefault(p,[]).append(n);parents.append(n)
        markers={n:rng.choice([1,10,500,9000]) for n in [100]+nodes if rng.random()<0.6}
        rows.append({"name":f"random-{index}","children":{str(k):v for k,v in children.items()},"root":100,"markers":{str(k):v for k,v in markers.items()},"expect":tree_waits(children,100,markers)})
    return rows

def generate():
    rng=random.Random(20261208)
    rule=rules();tree=trees(rng)
    return {"lendAfterMs":LEND_AFTER,"rules":rule,"trees":tree,"coverage":{"rules":len(rule),"lend":sum(r["expect"]=="lend" for r in rule),"resume":sum(r["expect"]=="resume" for r in rule),"keep":sum(r["expect"]=="keep" for r in rule),"trees":len(tree),"waiting":sum(t["expect"]>0 for t in tree)}}

def dump(value):return json.dumps(value,separators=(",",":"),ensure_ascii=False)+"\n"

if __name__=="__main__":
    value=generate();text=dump(value)
    print(fixture_update.expect_fixture(TARGET,text),value["coverage"])
