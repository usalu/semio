import os,signal,subprocess,sys,time
root=sys.argv[1]
def tree():
    R={}
    for l in subprocess.run(['ps','-Axo','pid=,ppid=,command='],capture_output=True,text=True,errors='replace').stdout.split('\n'):
        a=l.split(None,2)
        if len(a)>1: R[a[0]]=(a[1],a[2] if len(a)>2 else '')
    out=[]
    for p in R:
        q=p
        while q in R:
            if q==root: out.append(p);break
            q=R[q][0]
    return out,R
t,R=tree()
for p in t: print(p,R[p][1][-90:])
sys.exit("kill rule of 31 December, 13:50: this script only lists, whoever calls it looks at the list and ends exactly those numbers in a second command")
for s in(signal.SIGTERM,signal.SIGKILL):
    for p in t:
        try: os.kill(int(p),s)
        except ProcessLookupError: pass
    time.sleep(6)
    t=[p for p in t if subprocess.run(['ps','-p',p],capture_output=True).returncode==0]
    print(s.name,'left',t)
    if not t: break
