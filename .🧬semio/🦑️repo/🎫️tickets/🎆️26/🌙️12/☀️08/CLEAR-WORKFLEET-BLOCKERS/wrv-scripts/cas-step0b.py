import json,glob,collections,sys,time
start=1797289200000
ev=collections.defaultdict(list)
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[-3]
    for l in open(f,errors='replace'):
        try:j=json.loads(l)
        except Exception:continue
        if j.get('operation') not in('put','delete') or 'path' not in j:continue
        ev[j['path']].append((j['hlc'],o,j.get('sha256') if j['operation']=='put' else None,j.get('base'),j['operation'],bool(j.get('reassert'))))
ms=lambda h:int(h.split('-')[0])
hours=collections.Counter();pairs=collections.Counter();firstby=collections.Counter();chain=collections.Counter();cluster=collections.Counter()
for p,e in ev.items():
    e.sort()
    for i in range(1,len(e)):
        h,o,sha,base,op,re=e[i]
        if ms(h)<start or op!='put' or sha==e[i-1][2]:continue
        if sha not in {x[2] for x in e[:i-1] if x[2]}:continue
        pred=e[i-1]
        hours[time.strftime('%H',time.localtime(ms(h)/1000))]+=1
        pairs[(o,'after',pred[1],'same-author' if pred[1]==o else 'other')]+=1
        gap=(ms(h)-ms(pred[0]))/1000
        chain['gap<10s' if gap<10 else 'gap<5min' if gap<300 else 'gap<1h' if gap<3600 else 'gap>=1h']+=1
        cluster[time.strftime('%H:%M',time.localtime(ms(h)/1000))]+=1
print('by hour',sorted(hours.items()));print('gap',dict(chain))
for k,v in pairs.most_common(10):print(v,k)
print('busiest minutes',cluster.most_common(8))
