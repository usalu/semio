import re,os
R=os.path.expanduser("~/.local/share/semio/rce-logs/20261228/");F=["hour-before","hour-before-landing","hour-after","hour-23","hour-0050"];C=[]
for f in F:
    t=open(R+f+".txt").read();g=lambda k:int(re.search(re.escape(k)+r": \d+ / (\d+)",t)[1])
    ref=eval(re.search(r"refused by cause \d+ (\{.*?\})",t)[1]);cool=sum(eval(re.search(r"by scope (\{.*?\})",t)[1]).values())
    o=g("Tasks offloaded out");h=g("Remote cache action hits");m=g("Remote cache action misses");c=g("Units compiled");u=g("Units restored from the fleet cache");p=lambda x:f"{100*x/o:.1f}"
    C.append([re.match(r"\S+ - \S+",t)[0],o,p(ref.get("memory",0)),p(ref.get("queue-order",0)),str(round(100*cool/o)),p(g("Offload declined: queue timeout")),p(g("Offload declined: no idle machine")),p(g("Tasks refused")),p(g("Offloads fallen back to local")),ref.get("implementation-behind",0),f"{100*h/(h+m):.0f} %",f"{100*g('Remote cache refused: no answer within the deadline')/(h+m):.2f} %",f"{100*u/(u+c):.0f} %",c+u])
N=["window","offloaded tasks","refused for memory /100","refused, queue order /100","cool-down s /100","queue timeouts /100","no idle machine /100","tasks refused /100","fallbacks to local /100","refused, outdated tools","cache hit rate, actions","lookups without answer in time","units from the cache","units in all"]
for i,n in enumerate(N):print("| "+" | ".join([n]+[str(c[i]) for c in C])+" |"+("\n|"+"---|"*6 if i==0 else ""))
