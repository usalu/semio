#!/usr/bin/env python3
"""⏱️ copy-lock-watch.py <minutes>: who holds the copy lock and for how long, read from outside every two seconds: the holder has the lock open and no card in the line. One row per change, a sum per program at the end; changes nothing."""
import collections,os,re,subprocess,sys,time
H=os.path.expanduser("~/.local/share/semio/hub-slots/copy.lock");end=time.time()+60*float(sys.argv[1]);last=None;since=time.time();total=collections.Counter()
def call(*a):return subprocess.run(a,capture_output=True,text=True,env={**os.environ,"LC_ALL":"en_US.UTF-8"}).stdout
def name(p):
    c=call("ps","-ww","-o","command=","-p",str(p));tool=re.search(r"([\w-]+\.py)",c);stage=re.search(r"([\w-]+-stage)\b",c);turn=re.search(r"\b(turn-\d)\b",c);return " ".join(x.group(1) for x in(tool,stage,turn) if x) or "?"
while time.time()<end:
    cards={int(n.split("-")[2]) for n in os.listdir(H+".line") if n.count("-")==2 and n.split("-")[2].isdigit()};free=[int(x) for x in call("lsof","-t",H).split() if int(x) not in cards]
    now=free[0] if len(free)==1 else None if not free else tuple(free)
    if now!=last:
        if last is not None:total[label]+=time.time()-since
        label=" + ".join(name(p) for p in(now if isinstance(now,tuple) else [now])) if now is not None else "";print(time.strftime("%T"),f"after {time.time()-since:.0f} s:",label or "free",f"| {len(cards)} wait",flush=True);last=now;since=time.time()
    time.sleep(2)
if last is not None:total[label]+=time.time()-since
print("sum");[print(f"  {s:.0f} s {n}") for n,s in total.most_common()]
