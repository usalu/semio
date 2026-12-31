"""🔔️ Waits for the next news of the lock watcher and ends with it: a workspace Cargo cannot correct, an error, or the end of the loop. Misfits and offers are no news, follow-and-land.py takes care of them. Usage, from the checkout root: python3 -I lock-news.py"""
import os,re,sys,time
D=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";p=D+"lock-watch-rounds.log";pid=int(open(D+"lock-watch-loop.pid").read());quiet=re.compile(r'^Lock watch: |^Lock-Wache: |^Lock von |^Lock of .* fits again|^\s*$|"offered":0');n=len(open(p,errors="replace").read().split("\n"))-1
while True:
    L=open(p,errors="replace").read().split("\n")[n:]
    if any("annot correct" in l or "Traceback" in l or "error:" in l for l in L):
        time.sleep(3);print("NEWS");print("\n".join(l[:500] for l in open(p,errors="replace").read().split("\n")[n:] if l and not l.startswith("Lock von")));sys.exit(0)
    try:os.kill(pid,0)
    except OSError:print("THE LOOP IS GONE");sys.exit(1)
    time.sleep(15)
