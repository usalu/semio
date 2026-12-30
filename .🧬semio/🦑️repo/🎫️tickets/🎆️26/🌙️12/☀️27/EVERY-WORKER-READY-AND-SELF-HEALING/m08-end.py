"""🏁️ m08's reset, minute by minute, from the journals alone: ends with one line at the first put or delete of m08 after the start, at a delete, and when the list is empty and nothing more was sent for three minutes. Usage: m08-end.py [first] (with `first` the first-file event is already known)"""
import glob,json,os,sys,time
D='/Users/Shared/semio-store/v1/origins/g1-m08/';say=lambda *a:print(time.strftime('%T'),*a,flush=True)
pos={f:os.path.getsize(f) for f in glob.glob(D+'segments/*.jsonl')};known='first' in sys.argv;puts=dels=norm=0;last=time.time();shown=0;t0=time.time();part={}
while time.time()-t0<6*3600:
    new=[]
    for f in glob.glob(D+'segments/*.jsonl'):
        n=os.path.getsize(f);o=pos.get(f,0)
        if n>o:
            with open(f,'rb') as h: h.seek(o);b=part.pop(f,b'')+h.read(n-o)
            pos[f]=n;*l,r=b.split(b'\n')
            if r: part[f]=r
            for x in l:
                if x.strip():
                    try:new.append(json.loads(x))
                    except ValueError: say('unreadable line',x[:80])
    for e in new:
        s=json.dumps(e,ensure_ascii=False);d='"delete"' in s or '"remove"' in s;puts+=not d;dels+=d;norm+='📕️norm' in s
        if d and dels<=5: say('DELETE',s[:300])
    if new:
        last=time.time()
        if not known: say('EVENT FIRST SENT',len(new),'entries',json.dumps(new[0],ensure_ascii=False)[:300]);sys.exit()
    try:a=json.load(open(D+'attest.json'))
    except (OSError,ValueError): time.sleep(2);continue
    q=a['queue']
    if time.time()-shown>120: shown=time.time();say('incoming',q['incoming'],'checkout',q['checkout'],'files',a['files'],'of',a['expected'],'sent',puts,'deletes',dels,'norm',norm,'attest age',round(time.time()-a['wallMs']/1000))
    if dels>20: say('EVENT MORE THAN 20 DELETES',dels);sys.exit()
    if q['incoming']==0 and q['checkout']==0 and time.time()-last>180 and time.time()-a['wallMs']/1000<60: say('EVENT EMPTY and quiet for 3 min; sent',puts,'deletes',dels,'norm',norm);sys.exit()
    time.sleep(3)
