import json,os,re,collections,sys
S="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server";V=S+"/v1";CAS="/Users/ueli/.cache/semio/cas/v1/o"
pat=re.compile(rb'\x0a\x40([0-9a-f]{64})')
want=set(sys.argv[1:])
cas={};ac={}
for l in open(S+"/fleet/provenance.jsonl"):
    try:r=json.loads(l)
    except:continue
    if r.get('n')!='main':continue
    if r['k']=='cas':cas.setdefault(r['y'],[]).append((r['t'],r['o']))
    elif r['k']=='ac':ac[r['y']]=(r['t'],r['o'])
st={o:collections.Counter() for o in want}
ex={o:[] for o in want}
for key,(t,o) in ac.items():
    if o not in want:continue
    c=st[o];c['acPuts']+=1
    try:b=open(f"{V}/main/ac/{key[:2]}/{key}",'rb').read()
    except OSError:c['acAbsent']+=1;continue
    refs=set(m.decode() for m in pat.findall(b))
    if not refs:c['noRefs']+=1;continue
    for h in refs:
        disk=os.path.exists(f"{CAS}/{h[:2]}/{h[2:]}")
        rows=cas.get(h,[]);mine=[x for x in rows if x[1]==o];before=[x for x in mine if x[0]<=t];after=[x for x in mine if x[0]>t]
        k=("present" if disk else "missing")+"/"+("blob-put-by-origin-before-ac" if before else "blob-put-by-origin-after-ac" if after else "blob-put-by-other" if rows else "no-provenance-row")
        c[k]+=1
for o in want:
    print(o,dict(st[o]))
