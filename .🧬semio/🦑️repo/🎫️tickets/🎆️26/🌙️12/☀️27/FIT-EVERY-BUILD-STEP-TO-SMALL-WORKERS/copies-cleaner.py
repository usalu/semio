#!/usr/bin/env python3
"""🧹️ Clears light copies that were moved aside (`.gone-*` below `bounded-mirrors`), one after the other, a few files at a time, and only while the machine is calm: its sync has run for 30 minutes without a restart and the load is below 30; looks anew after every 500 entries and waits otherwise. Never follows a link, never leaves the folder. Start it under no-write-to-live.sh, and `nice -n 19` alone, never `taskpolicy`. The standing copies `turn-<number>` are not its business. Clearing one full copy at once cost 118 s of system time on 30 December. CLEAN_PAST_QUIET=1 (the age of the sync cannot be read inside the write lock, so its beat alone decides then) clears although the light line is paused (when it is paused for want of disk), CLEAN_LOAD names another limit of load. Usage: copies-cleaner.py [hours, default 6]"""
import os,sys,time
sys.dont_write_bytecode=True;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from sync_age import age,beat
home=os.path.realpath(os.path.expanduser("~/.local/share/semio/bounded-mirrors"));end=time.time()+3600*float((sys.argv[1:] or ["6"])[0]);done=[0]
def calm():
    while os.getloadavg()[0]>=float(os.environ.get("CLEAN_LOAD") or 30) or not os.environ.get("CLEAN_PAST_QUIET") and age()<1800 or beat()>3 or not os.environ.get("CLEAN_PAST_QUIET") and os.path.exists(os.path.expanduser("~/.local/share/semio/light-turns/quiet")):
        if time.time()>end:raise SystemExit("time is up")
        time.sleep(5 if os.environ.get("CLEAN_PAST_QUIET") else 60)
def step():
    done[0]+=1
    if done[0]%500==0:
        if time.time()>end:raise SystemExit("time is up")
        time.sleep(.2 if os.environ.get("CLEAN_PAST_QUIET") else 1);calm()
calm()
for n in sorted(x for x in os.listdir(home) if x.startswith(".gone-")):
    top=home+"/"+n
    if os.path.islink(top) or not os.path.isdir(top):continue
    began=time.time()
    for a,ds,fs in os.walk(top,topdown=False,followlinks=False):
        for f in fs:os.unlink(a+"/"+f);step()
        for d in ds:
            p=a+"/"+d;os.unlink(p) if os.path.islink(p) else os.rmdir(p);step()
    os.rmdir(top);print(time.strftime("%T"),"cleared",n,round(time.time()-began),"s",flush=True)
print("all cleared")
