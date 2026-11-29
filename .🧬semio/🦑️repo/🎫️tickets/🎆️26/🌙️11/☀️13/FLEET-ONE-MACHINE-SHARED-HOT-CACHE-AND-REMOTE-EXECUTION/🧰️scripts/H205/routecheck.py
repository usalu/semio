"""H205: routing census of the three tables with the Python reading over live + STAGES: unrouted, duplicated, filtered, missing, aggregated."""
import json,os,re,sys
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import platlaw as P
bare=re.compile(r"(?:^|[;{}])[ \t]*import\s*[\"']([^\"']+)[\"']",re.M)
for name,root in P.roots.items():
    t=json.loads(P.rd(P.tabs[name]));disc=P.discover(root);own=P.route(disc,t);helpers=set(t["helpers"]);known=set(disc)
    ent=lambda f:[s for s in own.get(f,[]) if "testNamePattern" not in s]
    agg=[]
    for f in disc:
        for tg in bare.findall(P.rd(os.path.join(root,f))):
            if tg.startswith("."):
                r=os.path.normpath(os.path.join(os.path.dirname(f),tg)).replace(os.sep,"/")
                if r in known:agg.append(f+" -> "+r)
    miss=[s["id"]+":"+f for s in t["suites"] for f in s.get("files",[]) if f not in known and not os.path.exists(os.path.join(root,f)) and not P.staged(os.path.normpath(os.path.join(root,f)))]
    print(name,"discovered",len(disc),"unrouted",[f for f in disc if f not in own and f not in helpers],"duplicated",[f for f in own if len(ent(f))>1],"filtered",[f for f in own if not ent(f)],"missing",miss,"aggregated",agg)
