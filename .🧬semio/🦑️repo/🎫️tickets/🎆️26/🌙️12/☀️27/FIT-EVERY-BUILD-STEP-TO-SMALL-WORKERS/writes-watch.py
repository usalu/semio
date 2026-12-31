#!/usr/bin/env python3
"""⏱️ Writes a small file every 100 ms for the given seconds and sorts the gaps by whether somebody lays a copy at that moment (the lock of gentle-copy.py is held), so that a gap is not blamed on the copy when the machine has it without one too. Prints per state: seconds, writes, median, the share over 1 s, the longest gap, the oldest beat of the sync; then the time of every gap over 1 s. Usage: writes-watch.py <seconds>"""
import fcntl,importlib.util,os,statistics,sys,tempfile,time
s=importlib.util.spec_from_file_location("g",os.path.join(os.path.dirname(os.path.abspath(__file__)),"gentle-copy.py"));g=importlib.util.module_from_spec(s);s.loader.exec_module(g)
lock=open(g.SLOTS+"/copy.lock","a")
def laying():
    try:fcntl.flock(lock,fcntl.LOCK_SH|fcntl.LOCK_NB)
    except BlockingIOError:return True
    fcntl.flock(lock,fcntl.LOCK_UN);return False
rows=[];began=last=time.monotonic();state=laying()
with tempfile.TemporaryDirectory(dir=os.path.expanduser("~/.local/share/semio")) as d:
    while time.monotonic()-began<float(sys.argv[1]):
        with open(d+"/small","w") as f:f.write("x");f.flush();os.fsync(f.fileno())
        now=time.monotonic();after=laying();rows.append(("copy" if state and after else "none" if not state and not after else "edge",now-last,g.beat_age(g.BEAT) or 0,time.strftime("%H:%M:%S"),os.getloadavg()[0]));last=now;state=after;time.sleep(.1)
for k in("copy","none","edge"):
    r=[x for x in rows if x[0]==k]
    if r:print(f"{k}: {sum(x[1] for x in r):.0f} s, {len(r)} writes, median gap {statistics.median(x[1] for x in r):.2f} s, over 1 s {sum(x[1]>1 for x in r)}, longest {max(x[1] for x in r):.2f} s, oldest beat {max(x[2] for x in r):.1f} s, load {min(x[4] for x in r):.0f} to {max(x[4] for x in r):.0f}")
print("over 1 s:",", ".join(f"{x[3]} {x[0]} {x[1]:.1f} s" for x in rows if x[1]>1) or "none")
