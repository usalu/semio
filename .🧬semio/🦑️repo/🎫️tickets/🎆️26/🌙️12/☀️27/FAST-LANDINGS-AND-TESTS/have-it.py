#!/usr/bin/env python3
"""📬️ have-it.py <stage> [<minutes>]: asks the Macs that send and receive whether every file of a landed stage lies on them with live's text, again every 20 seconds until all have it or the minutes (10) are over. Exit 0: all have all.
@see own-texts.py"""
import hashlib,importlib.util,json,os,sys,time,concurrent.futures as cf
T=os.path.dirname(os.path.abspath(__file__))+"/";sys.path.insert(0,T)
s=importlib.util.spec_from_file_location("o",T+"own-texts.py");o=importlib.util.module_from_spec(s);s.loader.exec_module(o)
M=["m07","m10","m14","m16","m18"];n=sys.argv[1];b=json.load(open(o.S+n+"/stage.json",encoding="utf8"))["bases"];P=sorted(b);W={p:hashlib.sha256(open(o.L+p,"rb").read()).hexdigest() for p in P};end=time.time()+60*float((sys.argv+["10"])[2]);left={m:P for m in M};at={}
while left:
    with cf.ThreadPoolExecutor(5) as e:got=dict(zip(left,e.map(lambda m:o.every(m,left[m],lambda p:len(open(o.L+p,"rb").read()),o.ask) or {},left)))
    for m in list(left):
        left[m]=[p for p in left[m] if got[m].get(p)!=W[p]]
        if not left[m]:at[m]=time.strftime("%T");del left[m];print("HAS ALL",m,at[m],flush=True)
    if not left or time.time()>end:break
    time.sleep(20)
for m,p in left.items():print("LACKS",m,len(p),"of",len(P),p[0][-70:])
sys.exit(bool(left))
