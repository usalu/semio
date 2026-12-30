"""⏱️ m08 every 20 s from store files alone: free disk, age of its attestation, start of its sync, its ground, and what healers order there. Ends with EVENT at: attestation older than 4 min, a new start of the sync, a ground other than before, less than 4.3 or 2.1 GiB free (each once), any healer action except disk collection and refused repairs. A disk collection is only written down. Usage: m08-minute.py [seen words: low verylow]"""
import glob,json,os,sys,time
O='/Users/Shared/semio-store/v1/origins/g1-m08/';A='/Users/Shared/semio-store/v1/fleet/heal/audit';seen=set(sys.argv[1:]);t0=time.time();P={};k0=None;said=0
say=lambda *a:print(time.strftime('%H:%M:%S'),*a,flush=True)
def j(f):
    try:return json.load(open(O+f))
    except (OSError,ValueError):return None
def new():
    r=[]
    for g in glob.glob(A+'/**/*.jsonl',recursive=True):
        if '/._' in g: continue
        try:n=os.path.getsize(g)
        except OSError: continue
        if g not in P: P[g]=n;continue
        if n>P[g]:
            with open(g,'rb') as o: o.seek(P[g]);b=o.read();e=b.rfind(b'\n')+1;P[g]+=e
            for l in b[:e].decode(errors='replace').split('\n'):
                if 'g1-m08' in l:
                    try:x=json.loads(l)
                    except ValueError: continue
                    if (x.get('peer') or x.get('target'))=='g1-m08' and x.get('action')!='heads-republish': r.append(x)
    return r
new();bad=0
while True:
    a,h,c=j('attest.json'),j('host.json'),j('activity.json')
    for x in new():
        t=((x.get('notice') or {}).get('en') or '')[:220];say('healer',x['healer'],x['action'],x['outcome'],t)
        if x['action'] not in('collect-disk','reap-zombies','end-orphans','sweep-worker-disk'): say('EVENT a healer acts on m08:',x['action'],x['outcome'],'by',x['healer']);sys.exit()
    if a:
        age=time.time()-a['wallMs']/1000;k=((c or {}).get('startedMs'),a.get('publishGround'));free=(h or {}).get('disk',{}).get('freeBytes',0)/2**30
        if k0 and k!=k0 and k[0]: say('EVENT new start or ground: was',k0,'now',k);sys.exit()
        k0=k if k[0] else k0
        if age>240:
            bad+=1
            if bad>1: say('EVENT no attestation for',round(age),'s; stage',(c or {}).get('stage'));sys.exit()
        else: bad=0
        if free and free<4.3 and 'low' not in seen: say('EVENT free',round(free,2),'GiB: below the reserve, new files wait');sys.exit()
        if free and free<2.1 and 'verylow' not in seen: say('EVENT free',round(free,2),'GiB');sys.exit()
        if free>4.6 and 'low' in seen and 'room' not in seen: say('EVENT ROOM IS BACK: free',round(free,2),'GiB; the sync writes new files again and the reset can end');sys.exit()
        if free and free<0.4 and 'zero' not in seen: say('EVENT free',round(free,2),'GiB: as good as full');sys.exit()
        if time.time()-said>300: said=time.time();say('free',round(free,2),'| attestation',round(age),'s old | sync since',time.strftime('%H:%M:%S',time.localtime(k0[0]/1000)) if k0 and k0[0] else None,'| ground',a.get('publishGround'),'| waiting',(a.get('queue') or {}).get('incoming'),'| stage',(c or {}).get('stage'))
    time.sleep(20)
