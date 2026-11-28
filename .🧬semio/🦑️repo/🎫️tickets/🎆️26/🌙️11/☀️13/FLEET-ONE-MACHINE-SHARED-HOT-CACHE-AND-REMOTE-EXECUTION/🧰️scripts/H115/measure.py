#!/usr/bin/env python3
"""H115 measure: RSS of repo tooling processes by role (ps only, read-only). Usage: measure.py [--json]"""
import subprocess,re,collections,sys,json
out=subprocess.run(["ps","-axo","pid=,ppid=,rss=,etime=,command="],capture_output=True,text=True).stdout
role=[("native launcher (repo mcp)",r"^repo mcp"),
("graph worker (bun --eval loader)",r"/bun --eval"),
("service host (resident)",r"script\.ts repo service host"),
("service slice-pool worker",r"slice-pool/\S*worker\.ts"),
("resident journal",r"journal/\S*main"),
("sidecar roles (agent/scheduler/cache/spool/graph/ready/pool)",r"sidecar/\S*\.ts (agent|scheduler|cache|spool|graph|ready|pool)\b"),
("graph runner/read",r"graph/\S*runner|repo graph\b"),
("replica supervisor",r"replica/\S*supervisor"),
("per-call CLI front (bun script.ts repo <verb>)",r"script\.ts repo \w+"),
("unit-cache / repo-watch / other bun",r"/bun |repo-watch")]
g=collections.defaultdict(list)
for l in out.splitlines():
    p=l.split(None,4)
    if len(p)<5: continue
    pid,ppid,rss,et,cmd=int(p[0]),int(p[1]),int(p[2])/1024,p[3],p[4]
    if "/bun" not in cmd.split(" ")[0] and not cmd.startswith("repo "): continue
    for name,pat in role:
        if re.search(pat,cmd): g[name].append((pid,round(rss),et)); break
tot=0;res={}
for name,_ in role:
    v=g.get(name,[]); s=sum(x[1] for x in v); tot+=s
    res[name]={"n":len(v),"sumMB":s,"maxMB":max([x[1] for x in v],default=0)}
res["TOTAL"]={"n":sum(x["n"] for x in res.values()),"sumMB":tot}
if "--json" in sys.argv: print(json.dumps(res,indent=1))
else:
    for k,v in res.items(): print(f"{k:62}{v['n']:>4}{v['sumMB']:>8} MB  max {v.get('maxMB','')}")
