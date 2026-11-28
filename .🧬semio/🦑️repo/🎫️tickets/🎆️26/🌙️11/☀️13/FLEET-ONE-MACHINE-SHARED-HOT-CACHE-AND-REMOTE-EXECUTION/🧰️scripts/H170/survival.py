import json,os,sys,collections,datetime
S="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server"
CAS="/Users/ueli/.cache/semio/cas/v1/o"
V=S+"/v1"
hr=lambda ms:datetime.datetime.fromtimestamp(ms/1000).strftime('%d-%H')
acput={};casput=collections.Counter();origins=collections.Counter()
for l in open(S+"/fleet/provenance.jsonl"):
    try:r=json.loads(l)
    except:continue
    if r['n']!='main':continue
    if r['k']=='ac':acput[r['y']]=(r['t'],r['o'],r.get('u',0))
    elif r['k']=='cas':casput[hr(r['t'])]+=1
byh=collections.defaultdict(lambda:[0,0,0,0])
byo=collections.defaultdict(lambda:[0,0,0])
def exists_blob(h):return os.path.exists(f"{CAS}/{h[:2]}/{h[2:]}")
for k,(t,o,u) in acput.items():
    h=hr(t);present=os.path.exists(f"{V}/main/ac/{k[:2]}/{k}")
    row=byh[h];row[0]+=1
    if not present:continue
    row[1]+=1
    try:meta=json.load(open(f"{V}/.meta/main/ac/{k[:2]}/{k}.json"));refs=meta['refs']
    except Exception:refs=None
    if refs is None:row[3]+=1;continue
    if refs and not all(exists_blob(x) for x in refs):row[2]+=1
    ob=byo[o];ob[0]+=1;ob[1]+=1;ob[2]+= 0 if all(exists_blob(x) for x in refs) else 1
print("hour(dd-hh) puts present present_dangling present_nometa")
for h in sorted(byh):print(h,*byh[h])
print("unit-shaped puts:",sum(1 for v in acput.values() if v[2]),"total ac puts",len(acput))
tot=collections.Counter(v[1] for v in acput.values());pres=collections.Counter()
for k,(t,o,u) in acput.items():
    if os.path.exists(f"{V}/main/ac/{k[:2]}/{k}"):pres[o]+=1
print("origin puts present");[print(o,tot[o],pres[o]) for o in sorted(tot)]
print("cas puts by hour",sorted(casput.items())[-40:])
