"""⏸️ Lets the comparison by sum rest while the store is slow: when the median wait of the last ten minutes' every line is above <ms>, my own `whole-by-sum.py` is stopped (SIGSTOP), and goes on after three lines in a row below it. New runs get the lowest processor priority; for the disk the program itself steps back while it reads live. Touches only processes of that one program of this user. Usage: sum-pause.py <ms> <hours>"""
import os,signal,subprocess,sys,time
most,end=float(sys.argv[1]),time.time()+float(sys.argv[2])*3600;held=False;low=set()
def mine():
    out=[]
    for l in subprocess.run(["ps","-axo","pid,uid,command"],capture_output=True,text=True,errors="replace").stdout.split("\n")[1:]:
        w=l.split(None,2)
        if len(w)==3 and int(w[1])==os.getuid() and "Python" in w[2].split(" -B")[0] and " whole-by-sum.py " in w[2] and "zsh" not in w[2]:out.append(int(w[0]))
    return out
def values(n):
    try:return [float(l.split("\t")[1]) for l in open("store-answer-2027-01-02.tsv").read().split("\n")[-n-1:] if l[:1].isdigit() and l.split("\t")[1] not in("","None")]
    except (OSError,ValueError,IndexError):return []
while time.time()<end:
    for p in mine():
        if p not in low:low.add(p);subprocess.run(["renice","10","-p",str(p)],capture_output=True)
        if held:
            try:os.kill(p,signal.SIGSTOP)
            except OSError:pass
    v=values(10)
    if not held and len(v)>=10 and min(v)>most:
        held=True;print(time.strftime("%T"),"PAUSE: store above",most,"ms for ten minutes",v[-3:],flush=True)
        for p in mine():os.kill(p,signal.SIGSTOP)
    elif held and max(values(3) or [9e9])<most:
        held=False;print(time.strftime("%T"),"GOES ON",v[-3:],flush=True)
        for p in mine():os.kill(p,signal.SIGCONT)
    time.sleep(15)
if held:
    for p in mine():os.kill(p,signal.SIGCONT)
