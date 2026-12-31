"""🔬️ Why a unit two machines compiled has two keys: for every slot (one unit of one crate in one configuration) that at least two machines stored within the window, takes the newest unit of each machine, compares the parts of the two keys, and follows differing dependencies down to the lowest unit that differs by itself. Counts causes by pair and by compile time. Input: the file of `collect-stored-units.py`. Usage: python3 -I why-two-machines-differ.py <units.jsonl> <hours> [examples]"""
import collections,itertools,json,sys
U=[json.loads(l) for l in open(sys.argv[1])];hours=float(sys.argv[2]);show=int(sys.argv[3]) if len(sys.argv)>3 else 0
now=max(u['at'] or 0 for u in U);C=collections.Counter
made={}
for u in U:
    for n,s in u['outs'].items():
        if n.endswith(('.rmeta','.rlib','.dylib')) or n.endswith('.semio-deps'):made.setdefault(s[:16],u)
W=[u for u in U if u['at'] and now-u['at']<hours*3600e3 and u['parts']];slots=collections.defaultdict(dict)
for u in sorted(W,key=lambda u:u['at']):slots[u['slot']][u['origin']]=u
several={s:o for s,o in slots.items() if len(o)>1}
print(f"{len(U)} units, {len(W)} in the last {hours:g} h, {len(slots)} slots, {len(several)} of them stored by two machines or more")
ext=sum(1 for u in W for k in u['parts'] if k.startswith('extern:'));hit=sum(1 for u in W for k,v in u['parts'].items() if k.startswith('extern:') and v in made);print(f"dependency digests found among the outputs in the store: {hit} of {ext}")
def own(a,b):
    d=[k for k in set(a['parts'])|set(b['parts']) if a['parts'].get(k)!=b['parts'].get(k)];return d
MEMO={};sys.setrecursionlimit(20000)
def cause(a,b):
    k=(a['key'],b['key'])
    if k not in MEMO:MEMO[k]=('chain in a circle',(a,b,[]));MEMO[k]=lowest(a,b)
    return MEMO[k]
def lowest(a,b):
    d=own(a,b);mine=[k for k in d if not k.startswith('extern:')]
    if 'source' in mine:
        f=[p for p in set(a['deps'])|set(b['deps']) if a['deps'].get(p)!=b['deps'].get(p)]
        inner=[p for p in f if not p.startswith('@@')];only=[p for p in f if (p in a['deps'])!=(p in b['deps'])]
        same=sorted(a['deps'].values())==sorted(b['deps'].values())
        return ('source differs, files equal' if same else 'source text differs'),(a,b,[] if same else [p for p in f if (a['deps'].get(p) or b['deps'].get(p)) not in (set(a['deps'].values())&set(b['deps'].values()))])
    if mine:
        kinds=sorted({k.split(':')[0] if k.startswith('env') else k for k in mine});return 'own: '+'+'.join(kinds)[:60],(a,b,mine)
    ex=[k for k in d if k.startswith('extern:')]
    if not ex:return 'all parts equal, key differs',(a,b,[])
    got=[]
    for k in ex:
        x,y=a['parts'].get(k),b['parts'].get(k)
        if x is None or y is None:got.append(('dependency present on one side only',(a,b,[k])));continue
        p,q=made.get(x),made.get(y)
        if p is None or q is None:got.append(('dependency no longer in the store',(a,b,[k])));continue
        if p['key']==q['key']:got.append(('same key, other bytes',(p,q,[k])));continue
        if p['slot']!=q['slot']:
            e=own(p,q);w=sorted({z for z in e if z.startswith('args.')});got.append(('dependency built in another configuration: '+'+'.join(w)[:50],(p,q,e)));continue
        got.append(cause(p,q))
    known=[g for g in got if g[0]!='dependency no longer in the store'];g=C(x[0] for x in known).most_common()
    if not known:return 'dependency no longer in the store',got[0][1] if got else (a,b,ex)
    for want in('source text differs','source differs, files equal'):
        for x in known:
            if x[0]==want:return x
    return known[0]
n=C();ms=C();first=C();files=C();pairs=0;ex=collections.defaultdict(list);between=C()
for s,o in several.items():
    for a,b in itertools.combinations(sorted(o),2):
        a,b=o[a],o[b];pairs+=1;d=own(a,b);first['+'.join(sorted({'extern' if k.startswith('extern:') else 'env' if k.startswith('env:') else k for k in d})) or 'nothing']+=1
        c,w=cause(a,b);n[c]+=1;ms[c]+=min(a['cost'] or 0,b['cost'] or 0);ex[c].append((a,b,w))
        if c=='source text differs':
            for p in w[2]:files[p]+=1
print(f"{pairs} pairs of machines with different keys\n\nWhat differs directly:");[print(f"{v:6} {k}") for k,v in first.most_common(12)]
print("\nLowest cause: pairs, share, compile seconds");[print(f"{v:6} {100*v/pairs:5.1f} % {ms[k]/1000:9.0f} s  {k}") for k,v in n.most_common(22)]
print("\nFiles behind 'source text differs':",len(files));[print(f"{v:6} {k[-120:]}") for k,v in files.most_common(14)]
for c,_ in n.most_common(6):
    for a,b,w in ex[c][:show]:print('\nEX',c,'|',a['crate'],a['origin'][:26],'vs',b['origin'][:26],'| at',w[0]['crate'],[str(z)[-90:] for z in w[2][:3]],[ (w[0]['rest'].get('values') or {}).get(z,'')[:120] for z in w[2][:2]],[ (w[1]['rest'].get('values') or {}).get(z,'')[:120] for z in w[2][:2]])
