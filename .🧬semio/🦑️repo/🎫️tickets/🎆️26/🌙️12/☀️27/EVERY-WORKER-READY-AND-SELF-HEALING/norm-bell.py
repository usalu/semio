"""🔔 Rings when anyone but the hub writes in norm over the landed text (or deletes there), when norm is sent whole, and when m16, m21, m07, m18, m10, m14, m17 have all read it with nothing of norm waiting. One line every 3 minutes. Usage: norm-bell.py <stage> [sent] (with `sent` the whole-sent bell is known)"""
import glob,hashlib,json,os,sys,time
L=os.path.expanduser('~/.local/share/semio/')+sys.argv[1];S='/Users/Shared/semio-store/v1/origins/';B=json.load(open(L+'/stage.json'))['bases'];h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None;R='/Users/ueli/Documents/semio/';W={p:h(R+p) for p in B};say=lambda *a:print(time.strftime('%T'),*a,flush=True)
t0=1798557300000;pos={f:0 for f in glob.glob(S+'*/segments/*.jsonl') if os.path.getmtime(f)*1000>t0};head={};hub={};shown=0;first=True;known='sent' in sys.argv;M=['m16','m21','m07','m18','m10','m14','m17']
for f in glob.glob(S+'*/segments/*.jsonl'):
    if time.time()-os.path.getmtime(f)>40*86400: continue
    for l in open(f,errors='replace'):
        if '"path":"' in l:
            try:e=json.loads(l)
            except ValueError: continue
            if e['path'] in W and e['hlc']>head.get(e['path'],('',))[0]: head[e['path']]=(e['hlc'],e.get('sha256'))
need={p for p,s in W.items() if s and head.get(p,(0,0))[1]!=s};say('ready; not sent yet',len(need),'of',len(W))
while 1:
    for f in glob.glob(S+'*/segments/*.jsonl'):
        n=os.path.getsize(f);o=pos.get(f,0)
        if f not in pos and os.path.getmtime(f)*1000<t0 or n<=o: continue
        with open(f,'rb') as r: r.seek(o);b=r.read(n-o)
        k=b.rfind(b'\n')+1;pos[f]=o+k
        for l in b[:k].split(b'\n'):
            if '📕️norm'.encode() not in l and b'hub/' not in l and '🎡️play'.encode() not in l and b'framework/' not in l: continue
            try:e=json.loads(l)
            except ValueError: continue
            p=e['path'];who=e['hlc'].split('-',2)[2]
            if int(e['hlc'][:13])<t0: continue
            if who=='g1-server' and '📕️norm' in p: hub[e.get('sha256')]=(int(os.path.basename(f)[:-6]),pos[f])
            if W.get(p) and e.get('sha256')==W[p]: need.discard(p)
            if who!='g1-server' and ('📕️norm' in p or p in W) and e.get('sha256')!=W.get(p) and '🗂️schema-document-index' not in p: say('EVENT NORM OVERWRITTEN by',who,e['operation'],p,(e.get('sha256') or '')[:10],'base',(e.get('base') or '')[:10],'landed',(W.get(p) or 'not in the stage')[:10]);sys.exit()
    row=[];all_in=True;end=max(hub.values(),default=(0,0))
    for m in M:
        try:a=json.load(open(S+f'g1-{m}/attest.json'))
        except (OSError,ValueError): all_in=False;continue
        c=a['cursors'].get('g1-server',{});behind=(c.get('segment',0),c.get('bytes',0))<end;w=sum(x in hub for x in a['queue'].get('blobs') or []);row.append(f"{m} {'behind' if behind else 'read'} {a['queue']['incoming']}/{w}");all_in&=not behind and not w
    if not need and not known: say('EVENT NORM SENT WHOLE',len(W),'files;',', '.join(row));sys.exit()
    if not need and all_in: say('EVENT NORM TAKEN by all seven;',', '.join(row));sys.exit()
    if time.time()-shown>180: shown=time.time();say('not sent yet',len(need),'|',', '.join(row))
    time.sleep(6)
