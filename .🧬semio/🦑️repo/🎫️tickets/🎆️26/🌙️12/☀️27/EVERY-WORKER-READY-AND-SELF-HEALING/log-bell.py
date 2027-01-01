"""🛎️ One bell for many logs: ends at the first new line that matches the pattern of its log, or when a program it names is gone, and prints what it saw. Reads only the size and the new end of each log every five seconds and starts no program. Usage: log-bell.py <hours> [<log>::<pattern>[::<pid>]]…"""
import os,re,sys,time
end=time.time()+float(sys.argv[1])*3600;L=[]
for a in sys.argv[2:]:
    f,p,*pid=a.split("::");L.append([f,re.compile(p),int(pid[0]) if pid else None,os.path.getsize(f) if os.path.exists(f) else 0])
def lives(p):
    try:os.kill(p,0);return True
    except ProcessLookupError:return False
    except PermissionError:return True
hit=[]
while time.time()<end and not hit:
    time.sleep(5)
    for x in L:
        f,p,pid,at=x;size=os.path.getsize(f) if os.path.exists(f) else 0
        if size>at:
            with open(f,"rb") as h:h.seek(at);b=h.read()
            cut=b.rfind(b"\n")+1;x[3]=at+cut;hit+=[f"{os.path.basename(f)}: {l[:420]}" for l in b[:cut].decode("utf8","replace").split("\n") if p.search(l)]
        if pid and not lives(pid):hit.append(f"{os.path.basename(f)}: ITS PROGRAM {pid} HAS ENDED");x[2]=None
if hit:
    time.sleep(10)
    print(time.strftime("%T"));[print(h) for h in hit[:30]]
else:print("time is up")
