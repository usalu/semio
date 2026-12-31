"""👁️ Watches the machines that hold unsent work and must not send it yet (six that could not read their seal, and m08 in an unfinished reset), from published records only: ends with one line when one is silent for 15 minutes, when a healer orders something that ends its sync, when one sends its first file, when the queue of m08 stays at zero for two minutes, or when its reset starts to move files: looked at every minute while its queue is below 100, every 150 s below the given number, again at once after a failed look; three failed looks in a row end the watch too. Usage: watch-six.py [hours] [low queue]"""
import collections,json,os,subprocess,sys,time
S='/Users/Shared/semio-store/v1/';A=S+'fleet/heal/audit/';six=['g1-m02','g1-m06','g1-m08','g1-m11','g1-m17','g1-m20','g1-m22'];bad=('restart-replica','restart-wedged','rebaseline','direct-restart','adopt-code','sync-on')
low=int(sys.argv[2]) if len(sys.argv)>2 else 100;end=time.time()+float(sys.argv[1] if len(sys.argv)>1 else 6)*3600;pos={os.path.join(d,f):os.path.getsize(os.path.join(d,f)) for d,_,fs in os.walk(A) for f in fs if not f.startswith('._')}
heads={m:json.load(open(f'{S}origins/{m}/head.json'))['hlc'] for m in six}
def behind(a):
    r=[]
    for o in os.listdir(S+'origins'):
        try:h=json.load(open(f'{S}origins/{o}/head.json'))
        except (OSError,ValueError):continue
        x=(a.get('cursors') or {}).get(o) or {}
        if o!='g1-m08' and (x.get('segment',-1),x.get('bytes',-1))<(h['segment'],h['bytes']):r.append(o)
    return r
zero=None;looked=0;failed=0
def swept():
    """Set-aside rounds of m08 of the last 15 minutes, grouped by event time: the end of its reset moves files under one common stamp. `None` when the look failed."""
    try:
        o=subprocess.run(['repo','fleet','mesh','call','g1-m08','lost','--json','--language=en','--input=-'],input=json.dumps({'op':'list','sinceMs':int(time.time()*1000-9e5),'limit':200}).encode(),capture_output=True,timeout=75,cwd='/Users/ueli/Documents/semio',env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'}).stdout.decode(errors='replace')
        c=collections.Counter(x.get('eventMs') for x in json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]['result']['rows'] if x.get('origin') in(None,'g1-m08'))
        return (c.most_common(1)[0][1],c.most_common(1)[0][0]) if c else (0,None)
    except Exception as e:print(time.strftime('%T'),'look into lost failed:',type(e).__name__,flush=True);return None
def stop(text): print(time.strftime('%d %b %T'),text,flush=True);sys.exit(0)
while time.time()<end:
    for m in six:
        try:a=json.load(open(f'{S}origins/{m}/attest.json'))
        except (OSError,ValueError):continue
        age=(time.time()*1000-a['wallMs'])/6e4
        try:age=min(age,(time.time()-json.load(open(f'/Users/Shared/semio-store/v1/origins/{m}/activity.json'))['wallMs']/1000)/60)
        except (OSError,ValueError):pass
        if age>15:stop(f'SILENT {m} for {age:.1f} min')
        if a.get('publishGround')=='ok' and m!='g1-m08':stop(f'SENDS AGAIN {m}: ground ok')
        if m=='g1-m08':
            q=(a.get('queue') or {}).get('incoming',999);zero=(zero or time.time()) if q==0 else None
            if zero and time.time()-zero>120:stop(f"QUEUE ZERO for over 2 minutes g1-m08; not read to the end: {behind(a) or 'NOTHING, it is caught up'}")
            if q<=low and time.time()-looked>(45 if q<100 else 150):
                looked=time.time();seen=swept();failed=0 if seen else failed+1
                if failed>2:stop(f"NO LOOK into lost of g1-m08 for three tries, queue {q}: look by hand")
                if not seen:looked=0
                n,stamp=seen or (0,None)
                if n>=20:stop(f'SWEEP RUNS on g1-m08: {n} new folders in lost with one stamp of its own, {stamp}')
        try:h=json.load(open(f'{S}origins/{m}/head.json'))['hlc']
        except (OSError,ValueError):h=heads[m]
        if h!=heads[m]:stop(f'FIRST FILE SENT by {m}: {h}')
    for d,_,fs in os.walk(A):
        for f in fs:
            if f.startswith('._'):continue
            p=os.path.join(d,f)
            try:
                size=os.path.getsize(p);old=pos.get(p,0)
                if size>old:
                    with open(p,'rb') as h:h.seek(old);text=h.read()
                    pos[p]=old+text.rfind(b'\n')+1
                    for l in text.split(b'\n'):
                        if not any(m.encode() in l for m in six):continue
                        try:e=json.loads(l)
                        except ValueError:continue
                        if e.get('peer') in six and e.get('action') in bad and e.get('outcome')=='started':stop(f"ORDER {e['action']} on {e['peer']} by {e['healer']} at {time.strftime('%T',time.localtime(e['atMs']/1000))}")
            except OSError:continue
    time.sleep(30)
print('time over, nothing happened')
