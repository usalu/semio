import json,collections,time
D='.cache/b/p/m/fleet/cache-server/v1/.retention/';now=time.time()*1000
H=collections.defaultdict(collections.Counter);AG=collections.defaultdict(list);col=[]
for l in open(D+'evictions.jsonl',errors='replace'):
    try:x=json.loads(l)
    except ValueError:continue
    if now-x.get('atMs',0)>24*3600e3:continue
    h=time.strftime('%d. %H h',time.localtime(x['atMs']/1000))
    if x['kind']=='drop':H[h][x.get('reason')]+=1;AG[h].append((x.get('ageMs') or 0)/3600e3)
    else:col.append((x['atMs'],x.get('entries'),x.get('reasons'),x.get('remaining'),round(x.get('referencedBlobBytes',0)/1e9,1),round(x.get('boundBytes',0)/1e9,1)))
for h in H:
    a=sorted(AG[h]);print(h,dict(H[h]),'age median',round(a[len(a)//2],1),'h, youngest tenth',round(a[len(a)//10],1),'h')
for c in col[-6:]:print(time.strftime('%H:%M:%S',time.localtime(c[0]/1000)),*c[1:])
