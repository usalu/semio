#!/usr/bin/env python3
"""[DEBUG] Samples the ready child once a second: process state/cpu, age of ready.json (record) and the latency of a probe write to the NFS store."""
import json,os,subprocess,sys,time
store,out,seconds=sys.argv[1],sys.argv[2],int(sys.argv[3])
ready=os.path.join(store,"ready.json"),
ready=ready[0]
probe=os.path.join(store,".probe-ready-sampler")
def pids():
    r=subprocess.run(["ps","-A","-o","pid=,ppid=,state=,%cpu=,rss=,etime=,command="],capture_output=True,text=True).stdout.splitlines()
    return [l.split(None,6) for l in r if "sidecar" in l and " ready" in l[-30:] and "bun" in l and "SEMIO" not in l]
with open(out,"a") as f:
    end=time.time()+seconds
    while time.time()<end:
        t0=time.time()
        try: row=json.load(open(ready)); age=int(t0*1000-row["updatedMs"]); st=row["state"]; pid=row["pid"]
        except Exception as e: age=-1;st=str(e);pid=0
        p=[x[:6] for x in pids()]
        t1=time.time()
        try:
            open(probe,"w").write(str(t1)); os.replace(probe,probe+".x")
        except Exception as e: pass
        lat=int((time.time()-t1)*1000)
        f.write(json.dumps({"t":time.strftime("%H:%M:%S",time.gmtime(t0)),"recAgeMs":age,"recState":st,"recPid":pid,"procs":p,"nfsProbeMs":lat})+"\n");f.flush()
        time.sleep(max(0,1-(time.time()-t0)))
