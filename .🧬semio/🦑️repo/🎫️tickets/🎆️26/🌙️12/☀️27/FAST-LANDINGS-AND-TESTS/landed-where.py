#!/usr/bin/env python3
"""🗺️ landed-where.py [<YYYY-MM-DD HH:MM since>] [<machine>...]: which machine has which of our landings. Takes every landing record since then, asks each machine for all files they touched, in pieces, and names per machine the landings whose files there are not live's text of today, with how many; a file several landings touched counts for the last one. Says beside it what the machine's own record says about its sync, and since when its promoted tool stands. A file too large for the mesh is counted apart. A machine that does not answer is named as such. Reads only.
@see own-texts.py for the way of asking"""
import concurrent.futures as cf,hashlib,importlib.util,json,os,sys,time
from importlib.machinery import SourceFileLoader as SL
T=os.path.dirname(os.path.abspath(__file__));l=SL("own",T+"/own-texts.py");s=importlib.util.spec_from_loader("own",l);o=importlib.util.module_from_spec(s);l.exec_module(o);S,L=o.S,o.L;R="/Users/Shared/semio-store/v1/origins/"
since=sys.argv[1] if len(sys.argv)>1 else "2026-12-31 21:20";M=sys.argv[2:] or o.macs.asked()
last={}
for at,stage,x in sorted((lambda j:(j["at"],j["stage"],x))(json.load(open(S+x+"/rollback.json"))) for x in os.listdir(S) if "-rollback-" in x and os.path.isfile(S+x+"/rollback.json")):
    if at<since or not os.path.isfile(S+stage+"/stage.json"):continue
    for p in json.load(open(S+stage+"/stage.json",encoding="utf8"))["bases"]:last[p]=(at,stage.removesuffix("-stage"))
live={p:o.sha(L+p) for p in last};size=lambda p:os.path.getsize(L+p) if os.path.isfile(L+p) else 0
with cf.ThreadPoolExecutor(6) as e:got=dict(zip(M,e.map(lambda m:o.every(m,sorted(last),size,o.ask),M)))
sys.path.insert(0,T);import sync_off
with cf.ThreadPoolExecutor(6) as e:OFF=dict(zip(M,e.map(lambda m:{True:"SYNC OFF",False:"sync runs",None:"sync: does not say"}[sync_off.off(m)],M)))
def rd(m,f):
    try:return json.load(open(f"{R}g1-{m}/{f}",encoding="utf8"))
    except (OSError,ValueError):return {}
print(f"LANDINGS SINCE {since}: {len(set(last.values()))}, {len(last)} files; live against each Mac, {time.strftime('%T')}")
for m in M:
    a,p=rd(m,"activity.json"),rd(m,"promoted.json");t=time.strftime("%H:%M",time.localtime(p["promotedAtMs"]/1000)) if p.get("promotedAtMs") else "?";sync=OFF[m]
    if got[m] is None:print(m,"NO ANSWER |",sync);continue
    bad={};blind=0
    for p_,x in live.items():
        h=got[m].get(p_,"not read")
        if h and len(h)!=64:blind+=1;continue
        if h!=x:bad.setdefault(last[p_],[]).append(p_)
    print(m,"|",sync,"| tool of",t,"|",("HAS ALL" if not bad else "differs in: "+"; ".join(f"{s} ({len(v)}, {at[11:16]})" for (at,s),v in sorted(bad.items())))+(f" | {blind} too large to read" if blind else ""))
