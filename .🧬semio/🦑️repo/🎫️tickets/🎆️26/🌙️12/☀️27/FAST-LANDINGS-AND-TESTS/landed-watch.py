"""👀️ Waits until every file of a stage is live, then until the cache server's log names a successor that listens. Reads only."""
import hashlib,json,os,sys,time
S=os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/';R='/Users/ueli/Documents/semio/';LOG=R+'.cache/f/sidecars/build-cache.log'
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
d=json.load(open(S+'stage.json'));gone=d['deletes'] if isinstance(d['deletes'],list) else list(d['deletes'])
want={p:None if p in gone else sha(S+'tree/'+p) for p in {*d['bases'],*gone}}
assert all(h or p in gone for p,h in want.items())
size=os.path.getsize(LOG) if os.path.exists(LOG) else 0;print('watching',len(want),'paths, log from byte',size,flush=True)
while True:
    left=[p for p,h in want.items() if sha(R+p)!=h]
    if not left:break
    time.sleep(10)
print('ALL LIVE',time.strftime('%H:%M:%S'),flush=True);end=time.time()+1200
while time.time()<end:
    if os.path.exists(LOG):
        if os.path.getsize(LOG)<size:size=0
        with open(LOG,'rb') as f:f.seek(size);new=f.read().decode('utf8','replace')
        hit=[l for l in new.split('\n') if 'successor' in l and 'listens' in l]
        if hit:print('HANDED OVER',time.strftime('%H:%M:%S'),hit[-1][:300]);break
    time.sleep(10)
else:print('NO HANDOVER within 20 minutes; last lines:');print(new[-1500:])
