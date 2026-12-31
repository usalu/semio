#!/usr/bin/env python3
"""✍️ Writes a small file every 100 ms beside a real copy, from the start of the run's log until it says `[time] copy done` (or ends, or 25 minutes), and prints the longest gap between two finished writes and the oldest beat of the sync. Changes nothing but its own file. Usage: writes-beside.py <log of the run>"""
import importlib.util,os,sys,tempfile,time
s=importlib.util.spec_from_file_location("g",os.path.join(os.path.dirname(os.path.abspath(__file__)),"gentle-copy.py"));g=importlib.util.module_from_spec(s);s.loader.exec_module(g)
log=sys.argv[1];end=time.monotonic()+1500
while not os.path.exists(log):
    if time.monotonic()>end:sys.exit("the run never started")
    time.sleep(1)
began=last=time.monotonic();gap=0.0;ages=[];n=0
with tempfile.TemporaryDirectory(dir=os.path.expanduser("~/.local/share/semio")) as d:
    while time.monotonic()<end:
        with open(d+"/small","w") as f:f.write("x");f.flush();os.fsync(f.fileno())
        now=time.monotonic();gap=max(gap,now-last);last=now;n+=1
        if n%3==0:ages.append(g.beat_age(g.BEAT))
        if n%10==0 and any(w in open(log,errors="replace").read() for w in("[time] copy done","OFFICIAL","nothing ran")):break
        time.sleep(.1)
print(f"{n} small writes in {time.monotonic()-began:.0f} s beside the laying; longest gap {gap:.2f} s; oldest beat {max((a for a in ages if a is not None),default=-1):.1f} s, unread {ages.count(None)} times")
