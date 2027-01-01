"""💽️ One bell for the disk of every Mac that reports: rings when one falls below <floor> GiB, and before that when it would reach the floor within <ahead> minutes at its pace of the last 30 minutes. A Mac that begins below the floor, or is known, rings only when it is a full GiB below the floor or below where it began; above the floor it may swing. Rings once per Mac and reason; ends at a ring, so that somebody looks, and is started again with `--known=<mac>,…` for those already told (they ring again only one GiB lower). Reads one small record per Mac every 30 seconds. Usage: disk-bell-all.py <floor> <ahead> <hours> [--known=g1-m02,…]"""
import collections,glob,json,os,sys,time
F,A,end=float(sys.argv[1]),float(sys.argv[2])*60,time.time()+float(sys.argv[3])*3600;known=set(next((a[8:] for a in sys.argv if a.startswith("--known=")),"").split(","));O="/Users/Shared/semio-store/v1/origins/";H=collections.defaultdict(list);base={};G=2**30
while time.time()<end:
    out=[]
    for p in sorted(glob.glob(O+"g1-m*/host.json")):
        m=p.split("/")[-2]
        try:h=json.load(open(p));t,f=h["atMs"]/1000,h["disk"]["freeBytes"]/G
        except(OSError,ValueError,KeyError):continue
        if time.time()-t>900:continue
        L=H[m]
        if not L or t>L[-1][0]:L.append((t,f))
        while L and t-L[0][0]>1800:L.pop(0)
        if m not in base:base[m]=f
        if f<F or m in known:
            if (m in known or base[m]<F):
                if f<F and f<=min(base[m],F)-1:out.append(f"{m} has lost another GiB: {f:.1f} GiB free")
            else:out.append(f"{m} is below {F:g} GiB: {f:.1f}")
        elif len(L)>4 and t-L[0][0]>=600:
            a=sorted(x for _,x in L[:3])[1];b=sorted(x for _,x in L[-3:])[1];rate=(a-b)/(t-L[0][0])
            if rate>0 and a-b>=.7 and (f-F)/rate<A:out.append(f"{m} would be at {F:g} GiB in {int((f-F)/rate/60)} minutes: {f:.1f} GiB free, {rate*3600:.1f} GiB an hour")
    if out:
        print(time.strftime("%T"));[print("RING",o) for o in out];break
    time.sleep(30)
else:print("time is over")
