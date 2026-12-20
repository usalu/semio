import json,sys
f=json.load(open(sys.argv[1])); out=[]
for c in f['cases']:
 rows=c['rows']; matches=[r for r in rows if r['image']==f['image']]
 out.append(len(matches)==1 and not matches[0]['mounts'] and f['device'] in matches[0]['devices'] and sum(f['device'] in r['devices'] for r in rows)==1)
print(json.dumps(out))
