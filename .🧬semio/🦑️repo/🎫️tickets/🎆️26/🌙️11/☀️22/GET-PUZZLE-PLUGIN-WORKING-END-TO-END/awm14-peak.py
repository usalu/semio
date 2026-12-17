import os,subprocess,sys,time
def tree(pid):
    kids=[pid];out=[]
    while kids:
        p=kids.pop();out.append(p)
        try:
            for t in os.listdir(f"/proc/{p}/task"):
                kids+=[int(x) for x in open(f"/proc/{p}/task/{t}/children").read().split()]
        except OSError:pass
    return out
def mem(p):
    r=s=0
    try:
        for l in open(f"/proc/{p}/status"):
            if l.startswith("VmRSS"):r=int(l.split()[1])
            if l.startswith("VmSwap"):s=int(l.split()[1])
    except OSError:pass
    return r,s
c=subprocess.Popen(sys.argv[1:]);pr=ps=0;t0=time.time()
while c.poll() is None:
    r=s=0
    for p in tree(c.pid):
        a,b=mem(p);r+=a;s+=b
    pr=max(pr,r);ps=max(ps,s);pt=max(0,0)
    time.sleep(1)
print(f"exit {c.returncode} wall {time.time()-t0:.0f}s peakRssMB {pr//1024} peakSwapMB {ps//1024}",flush=True)
