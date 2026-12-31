"""🪶️ Runs crate-folder.py of change-sets for a very large set of crates, gently for the hub: the same text, but the copying waits for the shared copy lock (hub-slots/copy.lock), uses two threads instead of six, pauses 2 ms after each file and stops below 28 GiB of free disk (what is laid until then stays and is named). Changes nothing in their script. Usage, from the checkout root: nice -n 19 python3 -I lay-a-large-folder-gently.py <arguments of crate-folder.py>"""
import os,sys
H=os.path.dirname(os.path.abspath(__file__));P=os.path.normpath(H+"/../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/crate-folder.py");t=open(P,encoding="utf8").read()
def sub(a,b):
    global t
    assert t.count(a)==1,("crate-folder.py has changed, look at it first",a);t=t.replace(a,b)
sub("def clone(f):\n",'''import fcntl,time
G=open(os.path.expanduser("~/.local/share/semio/hub-slots/copy.lock"),"a");print(len(L),"files to lay, waiting for the copy lock",time.strftime("%H:%M:%S"),flush=True);fcntl.flock(G,fcntl.LOCK_EX);print("has the lock",time.strftime("%H:%M:%S"),flush=True)
def clone(f):
    time.sleep(.002);s=os.statvfs(os.path.expanduser("~"))
    if s.f_bavail*s.f_frsize<28*2**30:raise SystemExit("below 28 GiB of free disk, stopped")
''')
sub("ThreadPoolExecutor(6)","ThreadPoolExecutor(2)");sub('print(len(seen),"crates whole,"','fcntl.flock(G,fcntl.LOCK_UN);print("laid",time.strftime("%H:%M:%S"),flush=True);print(len(seen),"crates whole,"')
sys.argv[0]=P;exec(compile(t,P,"exec"),{"__name__":"__main__","__file__":P})
