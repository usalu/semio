from collections import Counter
import json,pathlib,time,urllib.request,sys
def query(endpoint):
    req=urllib.request.Request('http://127.0.0.1:7820/api/'+endpoint,headers={'Authorization':'Bearer '+pathlib.Path('.cache/dashboard/access').read_text().strip()})
    with urllib.request.urlopen(req,timeout=90) as r: return json.load(r)
for endpoint in sys.argv[1:] or ['state','codebase']:
    start=time.monotonic()
    data=query(endpoint)
    now=int(time.time()*1000)
    nodes=data["nodes"]
    def freshness(n):
        t=n.get("activityAtMs",0)
        return 'missing' if not t else 'stale' if now-t>125000 else 'partial' if n.get('activityPartial') else 'fresh'
    print("replica stages",Counter(n.get("replicaStage") for n in nodes))
    rows=[row for n in nodes for row in n.get("activity",[])]
    print(endpoint,round(time.monotonic()-start,2),len(nodes),Counter((freshness(n),bool(n.get("error")) or n.get("online")==False) for n in nodes),Counter((r["kind"],bool(r.get("project")),r["source"]) for r in rows),flush=True)
    assert all(not set(r).difference({'kind','tool','source','pid','taskId','startedAtMs','atMs','project'}) for r in rows)
    if endpoint=='codebase':
        print('projects',len(data['projects']),'edit observations',sum(bool(w.get('editing')) for p in data['projects'] for w in p.get('workers',[])))
        assert any(n.get('activityAtMs') for n in nodes)
