#!/usr/bin/env python3
"""📉 disk-steps.py <minutes> <out>: free disk before and after each large step on the hub, read from outside: light turns, would-promote, type checks, what runs in the hub slot, clearing of copies, compiles. Looks every five seconds; a row when a step ends: from, to, minutes, free before, free after, difference in MiB, other steps beside it. Several run at once, so a difference belongs to all of them; the last column says to whom."""
import os,re,subprocess,sys,time
K=[("light turn",r"turn-mirror\.py \S*/([\w-]+-stage)|LIGHT_TURN"),("light run",r"one-after-another\.sh"),("would-promote",r"would-promote\.py (.+)"),("light types",r"stage-types-7\.sh ([\w-]+)"),("official types",r"typecheck-in-finished-pool\.sh \S*/([\w-]+)"),("clearing copies",r"copies-clear-list\.py"),("compile",r"(?:^|/)(rustc) |cargo (?:build|test|check|nextest)"),("stage cargo",r"repo (?:--\S+ )*stage (cargo|lock|test)")]
free=lambda:(lambda s:s.f_bavail*s.f_frsize//2**20)(os.statvfs("/System/Volumes/Data"));now={};out=open(sys.argv[2],"a",encoding="utf8");end=time.time()+60*float(sys.argv[1])
if out.tell()==0:out.write("| Step | From | To | Minutes | Free before | Free after | MiB | Beside it |\n|---|---|---|---|---|---|---|---|\n")
while time.time()<end:
    seen={}
    for l in subprocess.run(["ps","-Aww","-o","command="],capture_output=True,text=True,env={**os.environ,"LC_ALL":"en_US.UTF-8"}).stdout.split("\n"):
        if "disk-steps.py" in l or "snapshot-zsh" in l or "lockf " in l or "light-turn.py" in l or "hub-slot.py" in l:continue
        for k,p in K:
            m=re.search(p,l)
            if m:
                w=next((g for g in m.groups() if g),"") if m.groups() else "";seen[k+(" "+w.split("/")[-1][:46] if w and k not in("compile",) else "")]=1;break
    f=free();t=time.time()
    for s in seen:now.setdefault(s,[t,f,set(),t]);now[s][3]=t
    for s,(a,b,beside,last) in list(now.items()):
        beside|={x for x in seen if x!=s}
        if s not in seen and t-last>20:
            if last-a>40:out.write(f"| {s} | {time.strftime('%T',time.localtime(a))} | {time.strftime('%T',time.localtime(last))} | {(last-a)/60:.1f} | {b} | {f} | {f-b:+d} | {', '.join(sorted(beside))[:150]} |\n");out.flush()
            del now[s]
    time.sleep(5)
