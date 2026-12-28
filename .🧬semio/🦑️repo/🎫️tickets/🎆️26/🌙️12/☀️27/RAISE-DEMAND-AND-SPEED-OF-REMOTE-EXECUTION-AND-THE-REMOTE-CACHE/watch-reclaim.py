"""👁️ Waits for the next build cache reclaim and records what was true around it: free space against the reserve, the stamp of the last start, and starts of the cache role in between. Read only; ends at the first reclaim that keeps its start in the stamp file (the rule of 27 December), or after the given hours. Usage, from the checkout root: python3 -I watch-reclaim.py <hours>"""
import os,re,shutil,sys,time
log=".cache/f/sidecars/build-cache.log";stamp=".cache/b/r/m/u/reclaim.stamp";end=time.time()+3600*float(sys.argv[1]);reserve=29.84e9
position=os.path.getsize(log);known=None;below=None;say=lambda *parts:print(time.strftime("%H:%M:%S"),*parts,flush=True)
def read(path):
    try:return open(path).read().strip()
    except OSError:return None
say("watching; free",round(shutil.disk_usage(".").free/1e9,2),"GB; stamp",read(stamp));known=read(stamp)
while time.time()<end:
    time.sleep(20);free=shutil.disk_usage(".").free;size=os.path.getsize(log)
    if size<position:position=0
    with open(log,"rb") as file:file.seek(position);text=file.read().decode("utf8","replace");position=file.tell()
    if (free<reserve)!=below:below=free<reserve;say("below the reserve" if below else "above the reserve","free",round(free/1e9,2),"GB")
    for line in text.split("\n"):
        if re.search(r"started|listening|reclaim|stopped",line,re.I) and re.search(r"reclaim|cache (?:role|server|sidecar)|stopped",line,re.I):say("log:",line[:300])
    now=read(stamp)
    if now!=known:say("stamp",known,"->",now,"free",round(free/1e9,2),"GB");known=now;break
