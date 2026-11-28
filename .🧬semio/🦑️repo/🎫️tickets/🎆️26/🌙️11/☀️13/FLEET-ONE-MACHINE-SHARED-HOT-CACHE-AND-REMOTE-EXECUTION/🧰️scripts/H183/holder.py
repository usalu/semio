import json,glob,collections
R="/Users/ueli/Documents/semio/.cache/b/r/m/u/"
ev=[]
for f in glob.glob(R+"x/p*.jsonl")+[R+"x/e5auto.jsonl",R+"x/g.jsonl"]:
    for i,l in enumerate(open(f)):
        try:r=json.loads(l)
        except:continue
        if 'key' in r and 'kind' in r:ev.append(r)
bycrate=collections.defaultdict(list)
for r in ev:bycrate[r['crate']].append(r)
for v in bycrate.values():v.sort(key=lambda r:r['atMs'])
byproc=collections.defaultdict(list)
for r in ev:byproc[(r['pid'],r['crate'])].append(r)
for v in byproc.values():v.sort(key=lambda r:r['atMs'])
cls=collections.Counter();shown=0
for (pid,crate),v in byproc.items():
    for i,r in enumerate(v):
        if r['kind']!='lock-wait':continue
        n=[x for x in v[i+1:] if x['kind'] in('hit','remote-hit','miss','failed')]
        if not n or n[0]['kind']!='miss':continue
        T=r['atMs'];lo=T-r['waitedMs']
        oth=[x for x in bycrate[crate] if x['pid']!=pid and lo-120000<=x['atMs']<=T+500 and x['kind'] in('miss','hit','remote-hit','publish','failed','remote-skip','publish-skip')]
        same=[x for x in oth if x['key']==r['key']]
        if same:cls['holder event same key: '+','.join(sorted({x['kind'] for x in same}))]+=1
        elif oth:cls['holder events other key: '+','.join(sorted({x['kind'] for x in oth}))]+=1
        else:cls['no holder event at all']+=1
for k,v in cls.most_common(12):print(v,k)
