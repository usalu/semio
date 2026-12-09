import json,os,sys,hashlib,time,datetime
root='/Users/ueli/Documents/semio';blobs='/Volumes/semio-store/v1/blobs'
apply='--apply' in sys.argv
day=datetime.datetime(2026,12,8,8,5).timestamp()*1000;end=datetime.datetime(2026,12,8,8,7).timestamp()*1000
ev=json.load(open('/private/tmp/claude-501/s/488466868768/scratchpad/restore/last-events.json'))
stats={'candidates':0,'present':0,'noblob':0,'mismatch':0,'restored':0,'unsafe':0}
for p,e in ev.items():
    t=int(e['hlc'].split('-')[0])
    if e['operation']!='delete' or not(day<=t<end) or not e.get('base'):continue
    stats['candidates']+=1
    if p.startswith('/') or '..' in p.split('/'):stats['unsafe']+=1;continue
    dst=os.path.join(root,p)
    if os.path.lexists(dst):stats['present']+=1;continue
    b=os.path.join(blobs,e['base'][:2],e['base'])
    try:data=open(b,'rb').read()
    except OSError:stats['noblob']+=1;continue
    if hashlib.sha256(data).hexdigest()!=e['base']:stats['mismatch']+=1;continue
    if apply:
        os.makedirs(os.path.dirname(dst),exist_ok=True)
        tmp=dst+'.restore-tmp';open(tmp,'wb').write(data);os.replace(tmp,dst)
    stats['restored']+=1
print(stats)
