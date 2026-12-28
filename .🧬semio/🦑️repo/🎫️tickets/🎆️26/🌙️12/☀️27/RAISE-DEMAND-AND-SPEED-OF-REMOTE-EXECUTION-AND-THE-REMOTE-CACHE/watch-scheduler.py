"""👁️ Waits until the scheduler of the hub runs in a process that started after the given time, and counts 'failed 14' answers in the logs of the scheduler and of the fleet runs since then. Read only. Usage, from the checkout root: python3 -I watch-scheduler.py <HH:MM:SS of the landing, local> <minutes>"""
import glob,os,re,sys,time
day=time.strftime("%Y-%m-%d ");landed=time.mktime(time.strptime(day+sys.argv[1],"%Y-%m-%d %H:%M:%S"));end=time.time()+60*float(sys.argv[2]);log=".cache/f/sidecars/build-scheduler.log";iso=lambda t:time.strftime("%Y-%m-%dT%H:%M:%S",time.gmtime(t));seen=set();ready=None
def tail(path,size=400000):
    with open(path,"rb") as f:f.seek(0,2);f.seek(max(0,f.tell()-size));return f.read().decode("utf8","replace").split("\n")
while time.time()<end:
    for line in tail(log):
        if line[:19]>iso(landed) and re.search(r"code of the sidecar edited|code changed, restarting|handover",line) and line[:24] not in seen:
            seen.add(line[:24]);print(time.strftime("%H:%M:%S",time.localtime(time.mktime(time.strptime(line[:19],"%Y-%m-%dT%H:%M:%S"))-time.timezone)),line[25:].split(" / ")[0][:170],flush=True)
            if "listens, the old process" in line:ready=time.time()
    if ready and time.time()-ready>600:break
    time.sleep(15)
odd=0
for d in glob.glob(".cache/f/runs/*"):
    try:
        if os.path.getmtime(d+"/output.log")>landed and re.search(r"failed 14|refused by failed",open(d+"/output.log",errors="replace").read()):odd+=1;print("failed 14 in",os.path.basename(d))
    except OSError:pass
print("fleet runs with 'failed 14' since the landing:",odd,"| in the scheduler log:",sum("failed 14" in l or '"status":400' in l for l in tail(log) if l[:19]>iso(landed)),"| scheduler renewed:",bool(ready))
