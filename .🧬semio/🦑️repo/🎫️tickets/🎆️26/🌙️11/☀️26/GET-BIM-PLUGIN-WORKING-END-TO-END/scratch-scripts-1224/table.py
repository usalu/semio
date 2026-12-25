import json,sys
S=sys.argv[1]
V={k:json.load(open(f'{S}/{k}.json')) for k in ['live','merged','livesplit','mergedsplit','frozen','features']}
def over(r,w): return any(r[w][a]>r['limit'][a] for a in ('bytes','files','lines'))
def f(r,w):
    if r is None: return 'absent'
    x=r[w]; s=f"{x['lines']}/{x['bytes']}/{x['files']}"
    return f"**{s}**" if over(r,w) else s
names=sorted({n for k in ('live','merged') for n,r in V[k].items() if any(over(r,w) for w in ('lib','test','testAll'))})
for n in names:
    print(n.replace('semio-s-artifact-bim-model-',''))
    for k in V:
        r=V[k].get(n)
        print('   %-12s lib %s | test %s | testAll %s'%(k,f(r,'lib'),f(r,'test'),f(r,'testAll')))
for k in V:
    print(k,'over:',[n.replace('semio-s-artifact-bim-model-','') for n,r in V[k].items() if any(over(r,w) for w in ('lib','test','testAll'))])
    print(k,'new crates vs live over90:',[ (n.replace('semio-s-artifact-bim-model-',''),r['testAll']['lines']) for n,r in V[k].items() if n not in V['live'] and r['testAll']['lines']>3600])
