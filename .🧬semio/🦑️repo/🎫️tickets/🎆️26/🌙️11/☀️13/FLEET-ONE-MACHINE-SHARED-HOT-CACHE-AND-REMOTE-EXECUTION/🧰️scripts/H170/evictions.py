import json,collections,datetime
R="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1/.retention/"
hr=lambda ms:datetime.datetime.fromtimestamp(ms/1000).strftime('%d-%H')
col=collections.defaultdict(lambda:[0,0,0,0,0]);ages=[];never=0;n=0
for f in("evictions.jsonl.1","evictions.jsonl"):
    for l in open(R+f):
        try:r=json.loads(l)
        except:continue
        if r['kind']=='collection':
            c=col[hr(r['atMs'])];c[0]+=1;c[1]+=r['entries'];c[2]=max(c[2],r.get('boundBytes') or 0);c[3]=max(c[3],r.get('referencedBlobBytes') or 0);c[4]+=r['reasons'].get('budget',0)
        elif r['kind']=='graph-entry':
            n+=1;ages.append((r['atMs']-r['storedAt'])/3600000 if r.get('storedAt') else None);never+=r.get('accessed') is not None and r.get('storedAt') is not None and abs(r['accessed']-r['storedAt'])<2000
print("hour collections entriesRemoved maxBoundGB maxRefGB budget")
for h in sorted(col):c=col[h];print(h,c[0],c[1],round(c[2]/1e9,2),round(c[3]/1e9,2),c[4])
a=sorted(x for x in ages if x is not None)
print("graph-entry rows",n,"median age h",a[len(a)//2] if a else None,"p10",a[len(a)//10] if a else None,"p90",a[9*len(a)//10] if a else None,"never read",never)
