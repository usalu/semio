import json,sys,re
out={}
for r in json.load(sys.stdin):
 x=r['input']; p=x['device']; c=x['container']; matches=[v for v in x['rows'] if v['image']==x['image']]; relevant=lambda v: bool(re.fullmatch(re.escape(p)+r'(s[0-9]+)*',v) or re.fullmatch(re.escape(c)+r'(s[0-9]+)*',v))
 es=matches[0]['entities'] if len(matches)==1 else []; names=[v['device'] for v in es]; mounts=[v for v in es if v['mount'] is not None]
 out[r['id']]=(x['before']==x['after'] and p!=c and bool(re.fullmatch(re.escape(p)+r's[0-9]+',x['store'])) and bool(re.fullmatch(re.escape(c)+r's[0-9]+',x['volume'])) and x['physicalStores']==[x['store']] and x['volumes']==[x['volume']] and len(matches)==1 and len(names)==len(set(names)) and all(v in names for v in (p,c,x['store'],x['volume'])) and all(relevant(v) for v in names) and len(mounts)==1 and mounts[0]=={'device':x['volume'],'mount':'/Volumes/'+x['name']} and all(not relevant(e['device']) and e['mount']!='/Volumes/'+x['name'] for row in x['rows'] if row is not matches[0] for e in row['entities']))
print(json.dumps(out))
