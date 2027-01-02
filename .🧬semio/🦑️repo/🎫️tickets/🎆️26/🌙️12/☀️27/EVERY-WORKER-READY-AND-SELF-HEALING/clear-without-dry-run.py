"""🚑️ One real clearing of `repository-partitions` on a Mac whose dry run never answered, by the word of the coordinating session for g1-m15 (1 January 2027, about 22:16): the real run checks every store itself (lease, holders, open files), so the dry run protects nothing. It starts only after the moment given (when the hanging request has expired), and only when no build is registered twice, ten seconds apart. Then it writes what was taken and the free space for ten minutes. Usage: clear-without-dry-run.py <g1-m15> <not before HH:MM:SS> <give up HH:MM> <log>"""
import json,re,subprocess,sys,time
m,after,until,log=sys.argv[1:5];O=f"/Users/Shared/semio-store/v1/origins/{m}/";at=lambda s,f:time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+s,"%Y-%m-%d "+f));rd=lambda f:json.load(open(O+f));free=lambda:round(rd("host.json")["disk"]["freeBytes"]/2**30,2)
def say(*x):
    with open(log,"a") as h:print(time.strftime("%T"),*x,file=h)
    print(time.strftime("%T"),*x,flush=True)
def builds():
    g=rd("grants.json")
    if time.time()-g["atMs"]/1000>120:return ["record too old"]
    return [x["operation"] for x in g["top"] if x["operation"]!="interactive-service"]+(["more than listed"] if g["count"]>len(g["top"]) else [])
while time.time()<at(after,"%H:%M:%S"):time.sleep(2)
while True:
    if time.time()>at(until,"%H:%M"):say("GIVEN UP, no quiet minute:",builds());sys.exit(4)
    if not builds():
        time.sleep(10)
        if not builds():break
    time.sleep(4)
b=free();say("no build twice; free before",b);p=subprocess.run(["repo","--language=en","fleet","collect",m,"--what=repository-partitions","--wait=600"],capture_output=True,text=True,timeout=700,cwd="/Users/ueli/Documents/semio")
for l in (p.stdout+p.stderr).split("\n"):
    if l.strip() and not re.match(r"\[|Run |Asked",l):say("  ",l[:400])
say("exit",p.returncode,"free",free())
for k in range(10):time.sleep(60);say("free",free(),"builds",builds() or "none","waiting",rd("waiters.json")["count"])
say("LINE",m,"freed",round(free()-b,1))
