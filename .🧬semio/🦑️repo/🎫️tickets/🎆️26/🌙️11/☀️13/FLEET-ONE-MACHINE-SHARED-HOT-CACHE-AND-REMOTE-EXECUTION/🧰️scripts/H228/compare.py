import json,sys,os,collections,posixpath
G,POL=sys.argv[1:3]
pol=json.load(open(POL));R='/Users/ueli/Documents/semio'
own=json.load(open(G+'/owners.json'));owners=own['owners'];envs=own['envs']
def cfgenv(o):
    e=json.loads(envs[o['root']+'|'+o['config']]);
    return 'browser' if e['browser'] else 'dom' if e['environment'] in('jsdom','happy-dom') else 'node'
def ext(p):
    b=posixpath.basename(p);c=b.rfind('.');return '' if c<0 else b[c:]
def old(f):
    best=None
    for row in pol['declarations']:
        r=next(x for x in pol['runners'] if x['id']==row['runner'])
        if ext(f) not in r['extensions']:continue
        for p in row['paths']:
            if f==p or f.startswith(p+'/'):
                if best is None or len(p)>best[0]:best=(len(p),row)
    return None if best is None else (best[1]['runner'],best[1]['environment'],best[1]['id'])
tables=[(t['root']+'/',t) for t in pol['tables']]
rows=[l.rstrip('\n').split('\t') for l in open(G+'/tests.tsv',encoding='utf8')]
c=collections.Counter();dev=collections.defaultdict(list)
for f,imp in rows:
    if f.endswith('.rs') or f.endswith('.go'):
        new=('cargo-test' if f.endswith('.rs') else 'go-test','native','')
    elif imp=='bun-test':new=('bun-test','node','')
    elif imp=='vitest':
        o=owners.get(f)
        new=('vitest',cfgenv(o),'owned') if o else ('vitest','node','unowned')
    else:new=('both','','')
    o=old(f)
    key=(imp if imp!='none' else new[0], 'owned' if f in owners else 'unowned',  str(o and o[:2]), str(new[:2]))
    if o is None: c['undeclared',new[0]]+=1; dev['undeclared'].append(f);continue
    if o[:2]!=new[:2]:
        c[('diff',str(o[:2]),str(new[:2]),new[2])]+=1; dev[str(o[:2])+'->'+str(new[:2])+new[2]].append(f)
    else:c['same']+=1
for k,v in sorted(c.items(),key=str):print(v,k)
json.dump(dev,open(G+'/dev.json','w'),ensure_ascii=False,indent=0)
