import json,os,re,collections,datetime
S="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server";V=S+"/v1";CAS="/Users/ueli/.cache/semio/cas/v1/o"
hr=lambda ms:datetime.datetime.fromtimestamp(ms/1000).strftime('%d-%H')
pat=re.compile(rb'\x0a\x40([0-9a-f]{64})');seen=collections.defaultdict(set);n=collections.Counter()
for l in open(S+"/fleet/provenance.jsonl"):
    try:r=json.loads(l)
    except:continue
    if r['n']!='main' or r['k']!='ac':continue
    h=hr(r['t'])
    if h not in('28-16','28-17'):continue
    n[h]+=1
    try:b=open(f"{V}/main/ac/{r['y'][:2]}/{r['y']}",'rb').read()
    except OSError:continue
    for m in pat.findall(b):seen[h].add(m.decode())
for h in seen:
    tot=0
    for x in seen[h]:
        try:tot+=os.stat(f"{CAS}/{x[:2]}/{x[2:]}").st_size
        except OSError:pass
    print(h,"ac puts",n[h],"unique blobs still on disk",len(seen[h]),"bytes",round(tot/1e9,2),"GB")
