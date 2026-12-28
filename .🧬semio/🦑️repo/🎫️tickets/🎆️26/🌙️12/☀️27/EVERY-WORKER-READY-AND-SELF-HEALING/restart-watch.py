"""Reports a machine whose metrics show a restart (swap and compressed memory fall to nothing over a gap), a machine with a guard on "observe", and g1-m06 when its free memory falls below 1 GB. Reads the store only. Ends at `STOP-RESTART-WATCH` in the generated folder."""
import importlib.util,json,os,time
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location("m",T+"/metrics-history.py");m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
h=lambda ms:time.strftime("%d. %H:%M",time.localtime(ms/1000));known=set();first=True;modes={};low=0
while not os.path.exists(T+"/🗑️generated/STOP-RESTART-WATCH"):
    for o in sorted(x for x in os.listdir(m.O) if x.startswith("g1-")):
        try: q=m.rows(o,"t2")
        except Exception: continue
        S=[t for t in sorted(q) if t>time.time()*1000-7200000]
        for a,b in zip(S,S[1:]):
            x,y=q[a],q[b];k="host.memory.compressed";w="host.swap.used"
            if b-a>60000 and k in x and k in y and x[k][4]>1e9 and y[k][4]<0.7e9 and y.get(w,(0,)*5)[4]<5e7 and (o,b) not in known:
                known.add((o,b));print(time.strftime("%T"),("known" if first else "MACHINE RESTARTED"),o,h(a),"->",h(b),"free before",round(x.get("host.memory.available",(0,)*5)[4]/1e9,2),"GB",flush=True)
        try: j=json.load(open(m.O+o+"/memory.json"))
        except Exception: continue
        if time.time()*1000-j["atMs"]<600000 and modes.get(o)!=j["mode"]:
            if o in modes or j["mode"]!="enforce": print(time.strftime("%T"),"GUARD MODE",o,modes.get(o),"->",j["mode"],flush=True)
            modes[o]=j["mode"]
        if o=="g1-m06" and j["host"]["availableMegabytes"]<1000 and time.time()-low>600 and time.time()*1000-j["atMs"]<180000: low=time.time();print(time.strftime("%T"),"M06 MEMORY LOW",j["host"]["availableMegabytes"],"MB free, level",j["level"],flush=True)
    first=False;time.sleep(30)
