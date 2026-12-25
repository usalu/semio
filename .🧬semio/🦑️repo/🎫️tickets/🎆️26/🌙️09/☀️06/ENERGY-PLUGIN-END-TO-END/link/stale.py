"""🧹️ Removes the rebuilt libraries of the named crates and of everything that depends on them."""
import json,os,sys
u=json.load(open('/Users/ueli/.frz/energy-last-run/l/unit-graph-prototype-00.json'))['units']; R={i for i,x in enumerate(u) if x['target']['name'] in sys.argv[1:] and x['mode']=='build'}
assert R
while True:
    n=R|{i for i,x in enumerate(u) if any(d['index'] in R for d in x['dependencies'])}
    if n==R: break
    R=n
for name in sorted({u[i]['target']['name'] for i in R}):
    for e in('rlib','rmeta'):
        p=f'/Users/ueli/.frz/energy-link/crates/lib{name}.{e}'
        if os.path.exists(p): os.remove(p); print(name,end=' ') if e=='rlib' else None
print()
