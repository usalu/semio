import glob,json,collections,time
start=1797289200000
ev=collections.defaultdict(list)
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[-3]
    for l in open(f,errors='replace'):
        try:j=json.loads(l)
        except Exception:continue
        if j.get('operation') not in('put','delete') or 'path' not in j:continue
        ev[j['path']].append((j['hlc'],o,j.get('sha256') if j['operation']=='put' else None,j.get('base'),j['operation'],bool(j.get('reassert'))))
ms=lambda h:int(h.split('-')[0]);out=collections.defaultdict(list)
for p,e in ev.items():
    e.sort()
    for i in range(1,len(e)):
        h,o,sha,base,op,re=e[i]
        if ms(h)<start or op!='put' or sha==e[i-1][2] or sha not in {x[2] for x in e[:i-1] if x[2]}:continue
        m=time.strftime('%H:%M',time.localtime(ms(h)/1000))
        out[m].append((o,e[i-1][1],'noBase' if base is None else 'head' if base==e[i-1][2] else 'other','R' if re else '',p[-60:],int((ms(h)-ms(e[i-1][0]))/1000)))
for m in ('04:22','09:41','09:23','13:11','06:59'):
    print(m,len(out[m]));
    for r in out[m][:5]:print('  ',r)
