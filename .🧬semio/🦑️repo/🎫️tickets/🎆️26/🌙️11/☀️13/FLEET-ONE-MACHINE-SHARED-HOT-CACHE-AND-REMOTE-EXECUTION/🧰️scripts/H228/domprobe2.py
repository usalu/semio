import json,sys,re,collections,os
sys.path.insert(0,'/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H191')
src=open('/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H191/analyze-dom.py').read().split("gen=json.load")[0]
ns={};exec(src.replace('R="/Users/ueli/Documents/semio"','R="/Users/ueli/Documents/semio"'),ns)
G,POL=sys.argv[1:3]
pol=json.load(open(POL));owners=json.load(open(G+'/owners.json'))['owners']
def old(f):
    best=None
    for row in pol['declarations']:
        if row['runner']!='vitest':continue
        for p in row['paths']:
            if f==p or f.startswith(p+'/'):
                if best is None or len(p)>best[0]:best=(len(p),row['environment'])
    return best and best[1]
BR=re.compile(r'@vitest-environment\s+browser|from\s*["\'](@vitest/browser[a-z/-]*|playwright[a-z/-]*)["\']')
rows=[l.rstrip('\n').split('\t') for l in open(G+'/tests.tsv',encoding='utf8')]
c=collections.Counter();ex=collections.defaultdict(list)
for f,imp in rows:
    if imp!='vitest' or f in owners: continue
    o=old(f);raw=ns['read'](f)
    if BR.search(raw):new='browser'
    elif ns['STRONG'].search(raw):new='dom'
    else:
        u,g=ns['uses'](ns['strip'](raw));new='dom' if u else 'node'
    c[(o,new)]+=1
    if o!=new:ex[(o,new)].append(f)
for k,v in sorted(c.items(),key=str):print(v,k)
for k,v in ex.items():
    print(k)
    for x in v[:4]:print('   ',x[-100:])
json.dump({str(k):v for k,v in ex.items()},open(G+'/domdev2.json','w'),ensure_ascii=False)
