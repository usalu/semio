"""A line when our own processes on g1-m06 pass 12 GB (10-second ring of its metrics), at most one in five minutes. Reads the store only. Ends at `STOP-M06-WATCH`."""
import importlib.util,os,time
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location("m",T+"/metrics-history.py");m=importlib.util.module_from_spec(s);s.loader.exec_module(m);said=0;seen=0
while not os.path.exists(T+"/🗑️generated/STOP-M06-WATCH"):
    try:
        for tier in("t0","t1"):
            q=m.rows("g1-m06",tier)
            for t in sorted(q):
                v=q[t].get("process.repo.memory")
                if v and t>max(seen,time.time()*1000-120000):
                    seen=t
                    if v[2]>12e9 and time.time()-said>300: said=time.time();print(time.strftime("%T"),f"M06 OURS {v[2]/1e9:.1f} GB at",time.strftime("%T",time.localtime(t/1000)),"free",round(q[t].get("host.memory.available",(0,)*5)[4]/1e9,2),"GB",flush=True)
    except Exception: pass
    time.sleep(8)
