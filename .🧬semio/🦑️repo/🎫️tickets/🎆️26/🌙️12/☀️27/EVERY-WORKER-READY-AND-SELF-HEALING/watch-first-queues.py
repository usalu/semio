"""⏳️ Ends when at least the wanted number of machines publish who waits for memory, and prints each record's sums. Reads only the store. Usage: watch-first-queues.py [machines] [hours]"""
import glob,json,sys,time
n=int(sys.argv[1]) if len(sys.argv)>1 else 8;end=time.time()+3600*float(sys.argv[2] if len(sys.argv)>2 else 6)
while time.time()<end:
    r={}
    for f in glob.glob('/Users/Shared/semio-store/v1/origins/g1-*/waiters.json'):
        try:r[f.split('/')[-2]]=json.load(open(f))
        except (OSError,ValueError):pass
    if len(r)>=n:break
    time.sleep(30)
print(len(r),'machines publish')
for o,d in sorted(r.items()):print(o[3:],'waiting',d['count'],'wanted',d['wantedMegabytes'],'held',d.get('heldMegabytes',d.get('residentMegabytes')),'grantable',d.get('grantableMegabytes'),'longest',[(w['operation'],w.get('reason'),w['waitingSeconds']) for w in d['longest'][:3]])
