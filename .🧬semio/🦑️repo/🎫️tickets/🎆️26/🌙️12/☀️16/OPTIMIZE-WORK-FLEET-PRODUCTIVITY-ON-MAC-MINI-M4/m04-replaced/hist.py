import json,glob,collections,os,difflib,sys,subprocess
S='/Users/Shared/semio-store/v1/';R='/Users/ueli/Documents/semio/'
D=json.load(open('/private/tmp/claude-501/s/987926394926/scratchpad/damage2.json'))
k=lambda h:(int(h.split('-')[0]),int(h.split('-')[1]),h.split('-',2)[2])
want={x['path'] for x in D}
ev=collections.defaultdict(list)
for p in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(p,errors='replace'):
        if '"path": ".git/' in l: continue
        try:d=json.loads(l)
        except Exception: continue
        if d['path'] in want: ev[d['path']].append((k(d['hlc']),d['operation'],(d.get('sha256') or '')[:8],(d.get('base') or '')[:8] if isinstance(d.get('base'),str) else d.get('base'),d['hlc']))
for v in ev.values(): v.sort()
def blob(h):
    if not h: return None
    for c in (S+'blobs/'+h[:2]+'/'+h,):
        if os.path.exists(c): return open(c,'rb').read()
def disk(p):
    try:return open(R+p,'rb').read()
    except Exception:return None
