"""🔔️ Rings when live newly lacks at least five lines of a text that a Mac replaced from an older base or none: every five minutes `lost-to-an-older-base.py` since the given moment; cases of the first round and cases with fewer lines are only written down. Landings of the sender's own file do not count. With a <number> at the end it gathers: it ends at so many cases, or 30 minutes after the first. Usage: lost-bell.py <hours> <"dd.mm.yyyy HH:MM"> <list.tsv> <log> [<number>]"""
import os,subprocess,sys,time
H=os.path.dirname(os.path.abspath(__file__));end=time.time()+float(sys.argv[1])*3600;known=None;most=int(sys.argv[5]) if len(sys.argv)>5 else 1;rung=0;since=0
def say(*x):
    with open(sys.argv[4],"a") as h:print(time.strftime("%d. %T"),*x,file=h)
    print(time.strftime("%d. %T"),*x,flush=True)
while time.time()<end:
    r=subprocess.run(["nice","-n","5",sys.executable,"-B",H+"/lost-to-an-older-base.py",sys.argv[2],sys.argv[3]],capture_output=True,text=True)
    if r.returncode==0:
        R=[l.rstrip("\n").split("\t") for l in open(sys.argv[3],encoding="utf8") if l.strip()];now={(c[0],c[1],c[7]):c for c in R};new=[c for k,c in now.items() if known is not None and k not in known];ring=0
        for c in new:
            n=int(c[6].split(" ")[0]) if c[6][:1].isdigit() else 0;ring+=n>=5;say("RING" if n>=5 else "noted:",c[0],c[1],"over",c[2],"|",c[6],"|",c[7])
        if known is None:say("known from before",len(now))
        known=set(now)
        rung+=ring;since=since or (time.time() if ring else 0)
        if rung and (rung>=most or most>1 and time.time()-since>=1800):sys.exit(0)
    else:say("no round:",r.stderr.strip()[-160:])
    time.sleep(300)
