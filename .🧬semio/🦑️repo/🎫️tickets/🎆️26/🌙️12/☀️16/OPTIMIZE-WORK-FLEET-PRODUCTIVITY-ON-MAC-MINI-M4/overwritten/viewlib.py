import json,glob,collections,os,time,datetime,difflib
S='/Users/Shared/semio-store/v1/'
def txt(sha):
    try:return open(S+'blobs/'+sha[:2]+'/'+sha,'rb').read().decode()
    except Exception:return ''
_by=None
def chain(path):
    global _by
    out=[]
    for p in glob.glob(S+'origins/*/segments/*.jsonl'):
        if time.time()-os.path.getmtime(p)>120*3600: continue
        for l in open(p,errors='replace'):
            if path not in l: continue
            try:d=json.loads(l)
            except ValueError: continue
            if d['path']==path:
                a=d['hlc'].split('-',2);out.append((int(a[0]),a[2],d['operation'],(d.get('sha256') or '')[:8],(d.get('base') or '')[:8] if isinstance(d.get('base'),str) else None,d.get('sha256')))
    return sorted(out)
T=lambda ms:datetime.datetime.fromtimestamp(ms/1000).strftime('%d %H:%M')
