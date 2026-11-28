import json,os,re,collections,datetime,sys
S="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server";V=S+"/v1";CAS="/Users/ueli/.cache/semio/cas/v1/o"
hr=lambda ms:datetime.datetime.fromtimestamp(ms/1000).strftime('%d-%H')
acput={}
for l in open(S+"/fleet/provenance.jsonl"):
    try:r=json.loads(l)
    except:continue
    if r['n']=='main' and r['k']=='ac':acput[r['y']]=(r['t'],r['o'],r.get('u',0))
pat=re.compile(rb'\x0a\x40([0-9a-f]{64})')
sizes={}
def blob(h):
    if h in sizes:return sizes[h]
    try:s=os.stat(f"{CAS}/{h[:2]}/{h[2:]}").st_size
    except OSError:s=-1
    sizes[h]=s;return s
H=collections.defaultdict(lambda:collections.Counter());O=collections.defaultdict(lambda:collections.Counter());U=collections.Counter()
bytes_by_hour=collections.Counter();ent_by_hour=collections.Counter()
for k,(t,o,u) in acput.items():
    h=hr(t);H[h]['puts']+=1;O[o]['puts']+=1
    p=f"{V}/main/ac/{k[:2]}/{k}"
    try:b=open(p,'rb').read()
    except OSError:continue
    refs=set(m.decode() for m in pat.findall(b))
    sz=[blob(x) for x in refs]
    ok=all(s>=0 for s in sz)
    H[h]['present']+=1;O[o]['present']+=1
    if ok:
        H[h]['valid']+=1;O[o]['valid']+=1;bytes_by_hour[h]+=sum(sz);ent_by_hour[h]+=1
    elif any(s>=0 for s in sz):H[h]['partial']+=1;O[o]['partial']+=1
    else:H[h]['dangling']+=1;O[o]['dangling']+=1
print("hour puts present valid partial dangling validBlobMB validEntries")
for h in sorted(H):c=H[h];print(h,c['puts'],c['present'],c['valid'],c['partial'],c['dangling'],round(bytes_by_hour[h]/1e6),ent_by_hour[h])
print("origin puts present valid partial dangling")
for o in sorted(O):c=O[o];print(o,c['puts'],c['present'],c['valid'],c['partial'],c['dangling'])
