"""🌳️ Runs one command and prints its time and the highest resident memory of the command alone and of it with all its children together, looked at four times a second. usage: tree-peak.py <command>..."""
import subprocess,sys,time
t=time.time();c=subprocess.Popen(sys.argv[1:],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True);own=tree=most=0;at=0;kids=set()
while c.poll() is None:
    R={}
    for l in subprocess.run(['ps','-Ao','pid=,ppid=,rss='],capture_output=True,text=True).stdout.splitlines():
        a=l.split()
        if len(a)==3:R[int(a[0])]=(int(a[1]),int(a[2])//1024)
    S={c.pid};grew=True
    while grew:
        m={p for p,(q,_) in R.items() if q in S}-S;grew=bool(m);S|=m
    n=sum(R[p][1] for p in S if p in R);own=max(own,R.get(c.pid,(0,0))[1]);kids|=S-{c.pid};most=max(most,len(S)-1)
    if n>tree:tree=n;at=time.time()-t
    time.sleep(.25)
print(c.stdout.read().strip()[:700]);print(f'exit {c.returncode} {time.time()-t:.0f} s | alone {own} MB | with children {tree} MB at {at:.0f} s | children in all {len(kids)}, at once {most}')
