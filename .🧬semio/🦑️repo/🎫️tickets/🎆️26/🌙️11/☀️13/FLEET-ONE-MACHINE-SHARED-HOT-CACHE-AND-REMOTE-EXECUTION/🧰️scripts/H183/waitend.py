import json,glob,collections,statistics
R="/Users/ueli/Documents/semio/.cache/b/r/m/u/"
ev=[]
for f in glob.glob(R+"x/p*.jsonl")+[R+"x/e5auto.jsonl",R+"x/g.jsonl"]:
    for i,l in enumerate(open(f)):
        try:r=json.loads(l)
        except:continue
        if 'key' in r and 'kind' in r:r['_f']=f;r['_i']=i;ev.append(r)
byproc=collections.defaultdict(list)
for r in ev:byproc[(r['pid'],r['crate'])].append(r)
for v in byproc.values():v.sort(key=lambda r:(r['atMs'],r['_i']))
end=collections.Counter();sec=collections.Counter();ex=[]
med=collections.defaultdict(list)
for r in ev:
    if r['kind']=='miss':med[r['crate']].append(r['milliseconds'])
for v in byproc.values():
    for i,r in enumerate(v):
        if r['kind']!='lock-wait':continue
        nxt=[x for x in v[i+1:] if x['kind'] in('hit','remote-hit','miss','failed','bypass')]
        n=nxt[0] if nxt else None
        lab='none' if n is None else n['kind']+(':'+(n.get('reason') or '')[:12] if n['kind']=='hit' or n['kind']=='remote-hit' else '')
        end[lab]+=1;sec[lab]+=r['waitedMs']/1000
        if lab=='miss' and len(ex)<3:ex.append((r['crate'],r['waitedMs'],n['milliseconds'],r['key'][:10],n['key'][:10]))
print(dict(end));print({k:round(v) for k,v in sec.items()});print(ex)
