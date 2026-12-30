"""📦️ Ends with one line when the hub starts to send many git objects: 300 or more entries below `.git/` within two minutes in its own journal. Reads only what the journal grew by. Usage: watch-git-burst.py [hours]"""
import collections,os,sys,time
D='/Users/Shared/semio-store/v1/origins/g1-server/segments/';end=time.time()+float(sys.argv[1] if len(sys.argv)>1 else 10)*3600
names=lambda:[f for f in os.listdir(D) if not f.startswith('._')];pos={f:os.path.getsize(D+f) for f in names()};seen=collections.deque()
while time.time()<end:
    n=0
    for f in names():
        try:
            size=os.path.getsize(D+f);old=pos.get(f,0)
            if size<=old:continue
            with open(D+f,'rb') as h:h.seek(old);b=h.read(8<<20)
            cut=b.rfind(b'\n')+1;pos[f]=old+cut;n+=b[:cut].count(b'"path":".git/')
        except OSError:continue
    now=time.time();seen.append((now,n))
    while seen and seen[0][0]<now-120:seen.popleft()
    if sum(x[1] for x in seen)>=300:print(time.strftime('%d %b %T'),'BURST of git objects from the hub:',sum(x[1] for x in seen),'in two minutes');sys.exit(0)
    time.sleep(15)
print('time over, no burst')
