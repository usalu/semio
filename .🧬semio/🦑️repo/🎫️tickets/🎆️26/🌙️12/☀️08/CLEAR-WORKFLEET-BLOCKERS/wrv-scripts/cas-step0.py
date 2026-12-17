import json,glob,collections,sys
start=int(sys.argv[1]) if len(sys.argv)>1 else 1797289200000
ev=collections.defaultdict(list);bad=0;total=0
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[-3]
    for l in open(f,errors='replace'):
        try:j=json.loads(l)
        except Exception:bad+=1;continue
        if j.get('operation') not in('put','delete') or 'path' not in j:continue
        total+=1
        ev[j['path']].append((j['hlc'],o,j.get('sha256') if j['operation']=='put' else None,j.get('base'),j['operation'],bool(j.get('reassert'))))
def ms(h):return int(h.split('-')[0])
classes=collections.Counter();by=collections.defaultdict(collections.Counter);rows=[]
for p,e in ev.items():
    e.sort()
    for i in range(1,len(e)):
        h,o,sha,base,op,re=e[i]
        if ms(h)<start or op!='put':continue
        pred=e[i-1][2]
        if sha==pred:continue
        earlier={x[2] for x in e[:i-1] if x[2] is not None}
        old=sha in earlier
        if base==pred:kind='on-head'
        elif base is None:kind='no-base'
        elif base in earlier or base in {e[i-1][3]}:kind='stale-base'
        else:kind='foreign-base'
        if re:kind='reassert/'+kind
        cls=('revert-old-bytes/' if old else 'edit-new-bytes/')+kind
        classes[cls]+=1;by[cls][o]+=1
        if old and not kind.endswith('on-head'):rows.append((p,h,o,kind))
print('events',total,'torn lines',bad,'paths',len(ev),'window start ms',start)
for k,v in classes.most_common():print(v,k,dict(by[k]))
json.dump(rows,open('🗑️generated/wrv/cas-step0-reverts.json','w'),ensure_ascii=False)
print('revert rows (old bytes, base not head):',len(rows))
