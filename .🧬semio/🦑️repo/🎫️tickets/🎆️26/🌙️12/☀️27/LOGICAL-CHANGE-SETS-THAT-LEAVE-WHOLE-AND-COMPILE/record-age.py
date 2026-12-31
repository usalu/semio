"""🕰️ How old a machine's own record in the store gets: looks every second for <minutes>, says the share of time it was older than 30 s and the oldest. Usage: python3 -I record-age.py <minutes> <m21,m18…>"""
import collections,json,sys,time
A=collections.defaultdict(list);end=time.time()+60*float(sys.argv[1])
while time.time()<end:
    for m in sys.argv[2].split(","):
        for f in("attest","host","ready"):
            try:j=json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/{f}.json"));w=j.get("wallMs") or j.get("atMs")
            except(OSError,ValueError):continue
            if w:A[m,f].append(time.time()-w/1000)
    time.sleep(1)
for (m,f),v in sorted(A.items()):print(m,f,"older than 30 s in %.0f %% of the time; oldest %.0f s"%(100*sum(x>30 for x in v)/len(v),max(v)))
