import json,sys,collections
p=json.load(open(sys.argv[1]));nodes={n['id']:n for n in p['nodes']}
dt=p['timeDeltas'];s=p['samples'];self_t=collections.Counter()
for i,sid in enumerate(s):self_t[sid]+=dt[i] if i<len(dt) else 0
tot=sum(self_t.values());agg=collections.Counter()
for sid,t in self_t.items():
    c=nodes[sid]['callFrame'];agg[(c['functionName'] or '(anon)',c['url'].split('/')[-2:][-1] if c['url'] else '',c['lineNumber'])]+=t
print('total ms',tot/1000)
for k,t in agg.most_common(int(sys.argv[2]) if len(sys.argv)>2 else 25):print(f'{t/1000:9.0f} ms {100*t/tot:5.1f}%',k)
