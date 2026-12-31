#!/usr/bin/env python3
"""🧹️ Clears the folders of a list written by copies-unused.py, one after the other, a few entries at a time (main session, 30 December, 23:30: no load limit, pause while the last beat of the sync is older than 5 s). Only names below ~/.local/share/semio/bounded-mirrors that a fresh run of copies-unused.py still calls free; each is first renamed to `.gone-…`, so that nobody takes a half-cleared copy for a whole one. Links are removed, never followed. The kernel refuses every write outside that folder. Usage: copies-clear-list.py <list> <file for the fresh list>"""
import json,os,re,subprocess,sys,time
B=os.path.realpath(os.path.expanduser("~/.local/share/semio/bounded-mirrors"));HERE=os.path.dirname(os.path.abspath(__file__));BEAT=os.path.expanduser("~/Documents/semio/.cache/f/boot/beat.json")
def beat():
    try:return time.time()-json.load(open(BEAT))["wallMs"]/1000
    except (OSError,ValueError,KeyError):return 999
def room():
    s=os.statvfs(B);return s.f_bavail*s.f_frsize/2**30
if os.environ.get("CLEAR_LOCKED")!="1":
    subprocess.run([sys.executable,"-I",HERE+"/copies-unused.py",sys.argv[2]],check=True)
    os.execve("/usr/bin/sandbox-exec",["sandbox-exec","-p",f'(version 1)(allow default)(deny file-write* (subpath "/"))(allow file-write* (subpath "{B}") (subpath "/dev"))',sys.executable,"-I","-B",os.path.abspath(__file__),*sys.argv[1:]],{**os.environ,"CLEAR_LOCKED":"1"})
still={l.rstrip("\n") for l in open(sys.argv[2],encoding="utf8")};names=[l.rstrip("\n") for l in open(sys.argv[1],encoding="utf8")];first=room();count=0;paused=0
print(time.strftime("%T"),f"{len(names)} on the list, {room():.2f} GiB free",flush=True)
def step(act,path):
    global count,paused
    count+=1
    if count%200==0:
        time.sleep(.05)
        while beat()>5:time.sleep(1);paused+=1
    try:act(path)
    except PermissionError:os.chmod(os.path.dirname(path),0o700);act(path)
for p in names:
    if os.path.dirname(p)!=B or os.path.islink(p) or not os.path.isdir(p) or os.path.realpath(p)!=p or re.fullmatch(r"turn-\d",os.path.basename(p)):print("left:",p,"not a plain folder of the copies");continue
    if p not in still:print("left, no longer free:",os.path.basename(p));continue
    n=os.path.basename(p);gone=p if n.startswith(".gone-") else f"{B}/.gone-{n}-{os.getpid()}"
    if gone!=p:os.rename(p,gone)
    began=time.time();before=count
    for a,ds,fs in os.walk(gone,topdown=False,followlinks=False):
        for f in fs:step(os.unlink,a+"/"+f)
        for d in ds:step(os.unlink if os.path.islink(a+"/"+d) else os.rmdir,a+"/"+d)
    os.rmdir(gone);print(time.strftime("%T"),n[:80],count-before,"entries",round(time.time()-began),f"s, {room():.2f} GiB free",flush=True)
print(time.strftime("%T"),f"done: {count} entries, from {first:.2f} to {room():.2f} GiB free, paused {paused} s for the sync")
