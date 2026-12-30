"""🤫️ Lets the replica's history question finish: the running daemon asks `git log --name-only` over the whole history with a 10 s limit once per loop turn, about 45 s after "The replica resumed (gap)".
Warms that query from the start of a turn and pauses only our own compilers (`rustc.*3f08/c/`) while the daemon's query runs, at most 13 s, once per turn; ends when a three-digit batch is published, after 8 turns or 3 hours.

Usage: python3 -I publish-quiet.py
@see ./publication-1223.md
"""
import subprocess,time,os,signal
R="/Users/ueli/Documents/semio"; L=os.path.expanduser("~/Library/Logs/semio-fleet-replica.log")
A=["git","--no-optional-locks","-c","core.quotepath=false","log","--format=","--name-only","--no-renames","--no-color","-z","HEAD"]
def warmer(): return subprocess.Popen(A,cwd=R,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def pid(): return subprocess.run(["pgrep","-f","core.protectHFS=true .*log --format= --name-only"],capture_output=True,text=True).stdout.split()
def turns(): return int(subprocess.run(["grep","-c","The replica resumed (gap)",L],capture_output=True,text=True).stdout or 0)
def published(): return subprocess.run(["grep","-cE",r"Published [0-9]{3,} change",L],capture_output=True,text=True).stdout.strip()
def ours(): return [int(p) for p in subprocess.run(["pgrep","-f","rustc.*3f08/c/"],capture_output=True,text=True).stdout.split()]
def send(ps,s):
    for p in ps:
        try: os.kill(p,s)
        except (ProcessLookupError,PermissionError): pass
def say(*a): print(time.strftime("%H:%M:%S"),*a,flush=True)
p0=published(); end=time.time()+3*3600
for attempt in range(8):
    n=turns()
    while time.time()<end and turns()==n: time.sleep(1)
    if published()!=p0: say("a large batch is out"); break
    w=warmer(); t=time.time()
    while time.time()-t<300:
        if w.poll() is not None: w=warmer()
        g=pid()
        if g:
            s=time.time(); q=ours(); send(q,signal.SIGSTOP); w.kill()
            try:
                while pid() and time.time()-s<13: time.sleep(0.25)
            finally: send(q,signal.SIGCONT)
            say("query took",round(time.time()-s,1),"s, paused",len(q)); break
        time.sleep(0.25)
    if w.poll() is None: w.kill()
