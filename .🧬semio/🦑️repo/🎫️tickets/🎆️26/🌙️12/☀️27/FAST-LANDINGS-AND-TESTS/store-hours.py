#!/usr/bin/env python3
"""🕐️ store-hours.py [days]: once an hour for a week the time the small Macs wait for the shared store (hub-calm.py), with the hub's load and what heavy of ours ran, into store-hours.tsv, so that the limit of 300 ms is judged by more than one morning (coordinating session, 1 January 2027, 09:11)."""
import importlib.util,os,sys,time
T=os.path.dirname(os.path.abspath(__file__));F=T+"/store-hours.tsv";end=time.time()+86400*float((sys.argv[1:] or ["7"])[0])
while time.time()<end:
    try:
        s=importlib.util.spec_from_file_location("c",T+"/hub-calm.py");c=importlib.util.module_from_spec(s);s.loader.exec_module(c);q,e=c.store(50)
        if not os.path.isfile(F):open(F,"w").write("time\tmedian ms of the hour\thub load\theavy of ours now\teach\n")
        open(F,"a").write(f"{time.strftime('%Y-%m-%d %H:%M')}\t{'-' if q is None else round(q)}\t{os.getloadavg()[2]:.0f}\t{'yes' if c.ours() else 'no'}\t{' '.join(f'{m[3:]}={v:.0f}' for m,v in sorted(e.items()))}\n")
    except Exception as x:open(F,"a").write(f"{time.strftime('%Y-%m-%d %H:%M')}\t{type(x).__name__}\n")
    time.sleep(3600-time.time()%3600+5)
