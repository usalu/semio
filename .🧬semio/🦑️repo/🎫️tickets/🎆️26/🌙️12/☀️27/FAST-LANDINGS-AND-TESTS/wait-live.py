"""⏳️ Waits until every file of the named stages is on live (a file a later stage changed again counts when live holds that later text). Usage: python3 -I wait-live.py <HH:MM latest> <stage>... ; exit 0 all live, 1 not by then."""
import json,os,sys,time
H='/Users/ueli/.local/share/semio/';R='/Users/ueli/Documents/semio/';rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None
end=time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+sys.argv[1],'%Y-%m-%d %H:%M'));want={}
if end<time.time()-3600:end+=86400
for s in sys.argv[2:]:
    d=json.load(open(H+s+'/stage.json'));gone=set(d.get('deletes') or [])
    for p in d['bases']:want[p]=None if p in gone else rd(H+s+'/tree/'+p)
while True:
    left=[p for p,t in want.items() if rd(R+p)!=t]
    if not left:print('all live',time.strftime('%H:%M:%S'));sys.exit(0)
    if time.time()>end:print('NOT all live',len(left),'of',len(want),'missing:',[p.split('modules/')[-1] for p in left[:4]]);sys.exit(1)
    time.sleep(10)
