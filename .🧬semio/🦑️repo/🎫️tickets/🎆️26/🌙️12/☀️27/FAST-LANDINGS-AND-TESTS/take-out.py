#!/usr/bin/env python3
"""🧺️ take-out.py <part of a run's id>...: takes runs of the light line out that are started but still wait for their turn (`light-keeper.py drop` takes only those not started). A run that works already (a `[time]` line in its log) or has ended is left alone and named. Only the owner of a run, or somebody with their word, may call it. The job file stays beside as `.withdrawn`."""
import glob,json,os,signal,subprocess,sys
J=os.path.expanduser("~/.local/share/semio/light-turns/jobs/")
if len(sys.argv)<2:sys.exit(__doc__)
for part in sys.argv[1:]:
    hit=[f for f in glob.glob(J+"*.json") if part in os.path.basename(f)]
    if len(hit)!=1:print(part,"fits",len(hit),"runs, nothing done");continue
    f=hit[0];j=json.load(open(f));log=open(f[:-5]+".log",errors="replace").read() if os.path.exists(f[:-5]+".log") else ""
    if os.path.exists(f[:-5]+".result") or "[time]" in log:print("ended or works already, left alone:",j["id"]);continue
    os.rename(f,f+".withdrawn")
    if j.get("pid") and subprocess.run(["ps","-o","lstart=","-p",str(j["pid"])],capture_output=True,text=True).stdout.strip()==j.get("born"):os.killpg(os.getpgid(j["pid"]),signal.SIGTERM)
    print("taken out:",j["id"])
