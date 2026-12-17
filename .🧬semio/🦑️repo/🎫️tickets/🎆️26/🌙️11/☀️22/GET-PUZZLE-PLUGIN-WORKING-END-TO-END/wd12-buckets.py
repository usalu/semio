import json,sys,collections
d=json.load(open(sys.argv[1]))
nodes={n['id']:n for n in d['nodes']}
t=d['startTime'];per=collections.defaultdict(collections.Counter);tot=collections.Counter()
for sid,dt in zip(d['samples'],d['timeDeltas']):
    t+=dt;b=int((t-d['startTime'])/30e6)
    cf=nodes[sid]['callFrame'];k=cf['functionName']+' '+(cf['url'].split('/')+['','',''])[-3][-12:]
    per[b][k]+=1;tot[b]+=1
for b in sorted(tot):print(b*30,'s samples(ms)',tot[b],per[b].most_common(3))
