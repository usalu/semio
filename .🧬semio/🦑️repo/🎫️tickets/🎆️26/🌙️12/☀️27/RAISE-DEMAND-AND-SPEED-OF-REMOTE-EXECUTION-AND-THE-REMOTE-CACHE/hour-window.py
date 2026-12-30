"""📋️ One hour (or a given span) of remote execution in figures, to compare before and after a landing: scheduler refusals by cause, retries, declines and how many workers had headroom at each decline, the fleet's 60-minute counters and the busy cores now. Read only. Usage, from the checkout root: python3 -I hour-window.py [<HH:MM> <HH:MM>]  (local time; without: the last 60 minutes)"""
import collections,re,subprocess,sys,time
import os
os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
C=collections.Counter;iso=lambda t:time.strftime("%Y-%m-%dT%H:%M:%S",time.gmtime(t))
clock=lambda x:time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+x,"%Y-%m-%d %H:%M"))
a,b=(clock(sys.argv[1]),clock(sys.argv[2])) if len(sys.argv)==3 else (time.time()-3600,time.time())
kinds,refused,declined,cool=C(),C(),C(),C()
for l in open(".cache/f/sidecars/build-scheduler.log",errors="replace"):
    if not iso(a)<=l[:19]<iso(b):continue
    m=re.match(r"\S+ scheduler (\w+)",l)
    if not m:continue
    kinds[m[1]]+=1
    if m[1]=="refused":
        c=re.search(r" by \S+: ([a-z-]+)",l);refused[c[1] if c else "inputs"]+=1
        c=re.search(r"cool-down (\d+)s \((\w+)",l)
        if c:cool[c[2]]+=int(c[1])
    if m[1]=="declined":
        c=re.search(r"(\d+) workers, (\d+) compatible.*?, (\d+) with headroom, (\d+) eligible",l);declined["pinned" if "pinned" in l else "other" if not c else f"{c[3]} with headroom, {c[4]} eligible"]+=1
print(time.strftime("%H:%M",time.localtime(a)),"-",time.strftime("%H:%M",time.localtime(b)));print("events",dict(kinds));print("refused by cause",sum(refused.values()),dict(refused.most_common()));print("cool-down seconds by scope",dict(cool));print("declined",dict(declined.most_common(12)))
text=subprocess.run(["repo","fleet","status","--language=en","--section=rates"],capture_output=True,text=True).stdout
for l in text.split("\n"):
    if re.search(r"Tasks offloaded|fallen back|Tasks refused|warden|no idle|queue timeout|Units compiled|Units restored from the fleet|action (hits|misses)|within the deadline",l):print(l.strip())
text=subprocess.run(["repo","fleet","status","--language=en"],capture_output=True,text=True).stdout
print(next((l for l in text.split("\n") if l.startswith("Machines:")),""));[print(l.strip()[:200]) for l in text.split("\n") if "memory level" in l]
