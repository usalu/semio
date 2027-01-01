"""💽️ How much free disk one test file of the copy turn-9 takes while it runs, and how far the rest of the machine moves before and after it: outside/disk-of-a-test.py <file below the copy>, from the checkout root. Starts only with 34 GiB free and ends the run by its own process group below 29."""
import os,signal,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));free=lambda:(lambda s:s.f_bavail*s.f_frsize/2**30)(os.statvfs("/System/Volumes/Data" if os.path.isdir("/System/Volumes/Data") else "/"))
def look(seconds):
    rows=[]
    for _ in range(int(seconds/2)):rows.append(free());time.sleep(2)
    return rows
a=look(20);print(f"{time.strftime('%T')} before: {min(a):.1f} to {max(a):.1f} GiB free",flush=True)
if a[-1]<34:sys.exit("less than 34 GiB free, nothing started")
p=subprocess.Popen([T+"/under-the-lock.sh",sys.argv[1]],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,start_new_session=True);rows=[];t=time.time()
while p.poll() is None:
    rows.append((round(time.time()-t),free()))
    if rows[-1][1]<29:os.killpg(p.pid,signal.SIGTERM);print("STOPPED below 29 GiB");break
    time.sleep(2)
out=p.communicate()[0];low=min(rows,key=lambda r:r[1]);print(f"{time.strftime('%T')} during {rows[-1][0]} s: lowest {low[1]:.1f} GiB at second {low[0]}; every 10 s:",*(f"{f:.1f}" for s,f in rows[::5]))
b=look(20);print(f"{time.strftime('%T')} after: {min(b):.1f} to {max(b):.1f}");print(out.strip()[-160:])
