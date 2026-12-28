#!/usr/bin/env python3
"""🛎️ Lists per machine the long-running services among the largest processes it publishes (`memory.json`: `tree`, `subjects.top`), with parent, age, CPU share and memory, and the agent sessions of its directory; read-only. Usage: python3 -I services-census.py"""
import glob,json,time
S="/Users/Shared/semio-store/v1/origins/";now=time.time()*1000;sumup=[]
def kind(c):
    return "os server" if "mcp stdio os" in c else "repo mcp" if " mcp" in c and "repo" in c and "stdio" not in c else "browser-tools" if "browser-tools" in c else "playground" if "dev playground" in c else "daemon" if "replica run" in c else "app" if any(x in c for x in("ChatGPT","Claude.app","Codex","Cursor")) else None
for f in sorted(glob.glob(S+"*/memory.json")):
    o=f.split("/")[-2]
    try:m=json.load(open(f))
    except (OSError,ValueError): continue
    if now-m["atMs"]>600000: continue
    rows={}
    for t in m["subjects"]["top"]: rows[t["pid"]]={**t,"command":t["owner"],"parent":None}
    for t in m.get("tree") or []: rows[t["pid"]]={**rows.get(t["pid"],{}),**t}
    try:ses=json.load(open(S+o+"/agents/directory.json"))["directory"]["sessions"]
    except (OSError,ValueError,KeyError): ses=[]
    print("##",o,"sessions:",", ".join(f"{s['client']} {s['state']} ({round((now-s['lastActivityMs'])/60000)} min)" for s in ses) or "none")
    for t in sorted(rows.values(),key=lambda t:-t["megabytes"]):
        k=kind(t["command"])
        if not k: continue
        p=t["parent"];up="?" if p is None else "NO PARENT (1)" if p==1 else (rows[p]["command"][-46:] if p in rows else f"pid {p}")
        h=t["elapsedSeconds"]/3600;cpu=100*t["cpuSeconds"]/max(1,t["elapsedSeconds"]);sumup.append((k,o,t["megabytes"],p,h))
        print(f"   {k:13}{t['megabytes']:6} MB {h:6.1f} h cpu {cpu:5.1f} %  pid {t['pid']:6} parent {up}")
print()
for k in sorted({s[0] for s in sumup}):
    r=[s for s in sumup if s[0]==k];print(f"{k:13} n {len(r):3} MB {sum(s[2] for s in r):6}  median {sorted(s[2] for s in r)[len(r)//2]:5} without parent {sum(s[3]==1 for s in r)}  parent unknown {sum(s[3] is None for s in r)}  older 3 h {sum(s[4]>3 for s in r)}")
