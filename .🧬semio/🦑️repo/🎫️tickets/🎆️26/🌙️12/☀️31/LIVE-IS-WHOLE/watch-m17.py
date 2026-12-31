"""👁️ Watches my one job on g1-m17 by the machine's own records: ends nothing (one-job-past-a-mark.py stops the job itself below its limit) and writes the lowest disk, the lowest available memory and the highest observed memory of a carried job. Usage: python3 -I watch-m17.py <name> <log> <stopped mark>; ends when that program is gone."""
import json,os,subprocess,sys,time
name,log,mark=sys.argv[1:4];B="/Users/Shared/semio-store/v1/origins/g1-m17/";low=avail=10**9;peak=0;seen=False;end=time.time()+7200
def say(*w):open(log,"a").write(time.strftime("%Y-%m-%dT%H:%M:%S ")+" ".join(map(str,w))+"\n")
def starter():return [int(l.split()[0]) for l in subprocess.run(["ps","-axo","pid=,args="],capture_output=True,text=True).stdout.splitlines() if "one-job-past-a-mark.py g1-m17" in l and f"first-free-{name}.log" in l and "start-when-free" not in l]
say("watches",name)
while time.time()<end:
    time.sleep(5);ids=starter()
    if not ids:
        if seen or os.path.exists(mark+".over"):break
        continue
    seen=True
    try:h=json.load(open(B+"host.json"));m=json.load(open(B+"memory.json"));g=json.load(open(B+"grants.json"))
    except (OSError,ValueError):continue
    disk=h["disk"]["freeBytes"]/2**30;low=min(low,disk);avail=min(avail,m["host"]["availableMegabytes"]);peak=max([peak]+[x.get("observedMegabytes") or 0 for x in g["top"] if x["operation"]=="remote-execution"])
say(f"over: lowest disk {low:.1f} GiB, lowest available {avail} MB, highest observed memory of remote-execution {peak} MB")
