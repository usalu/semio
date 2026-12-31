"""🗂️ Writes one JSON line for every compiled unit in the hub's cache: crate, slot, machine, time, cost, the parts of its key (`keyComponents`), the contents it read and its outputs. Reads only. Usage, from the checkout root: python3 -I collect-stored-units.py <file>"""
import json,os,re,sys
A='.cache/b/p/m/fleet/cache-server/v1/main/ac/';O=os.path.expanduser('~/.cache/semio/cas/v1/o/');n=lost=0
with open(sys.argv[1],'w') as out:
    for d in sorted(os.listdir(A)):
        for e in os.scandir(A+d):
            try:b=open(e.path,'rb').read()
            except OSError:continue
            i=b.find(b'unit.json')
            if i<0 or i>40:continue
            m=re.search(rb'@([0-9a-f]{64})',b[i:i+90])
            if not m:continue
            h=m.group(1).decode()
            try:j=json.loads(open(O+h[:2]+'/'+h[2:],'rb').read())
            except (OSError,ValueError):lost+=1;continue
            k=j.get('keyComponents') or {}
            out.write(json.dumps(dict(key=j['key'],slot=j['slot'],crate=j['crate'],origin=k.get('origin'),at=j.get('createdMs'),cost=j.get('costMs'),parts=k.get('components') or {},rest={x:k[x] for x in k if x not in('origin','components')},deps={r['path']:r['sha256'][:16] for r in j.get('dependencies') or []},env={r['name']:r.get('value') for r in j.get('environment') or []},outs={r['name']:r['sha256'] for r in j.get('outputs') or []},platform=j.get('platform')),ensure_ascii=False)+'\n');n+=1
print(n,'units,',lost,'descriptions not in the store')
