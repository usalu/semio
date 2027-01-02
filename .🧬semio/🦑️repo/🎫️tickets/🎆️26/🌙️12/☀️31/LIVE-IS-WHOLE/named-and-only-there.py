"""🗺️ Of the files that live names and lacks (fast-landings' left-behind-now.json), those that stand in no waiting stage: which of the Macs named here has them, since when, and whether their texts agree. Writes nothing on the Macs and lays nothing. Usage, from the checkout root: python3 -I named-and-only-there.py <out.tsv> [<mac>…]"""
import collections,json,os,sys,time
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import ask_mac
S=os.path.expanduser('~/.local/share/semio/');d=json.load(open(S+'fast-landings/left-behind-now.json',encoding='utf8'));L={x['path']:x for v in d['files'].values() for x in(v if isinstance(v,list) else [v])}
P=[p for p in L if not os.path.exists(p)];I=collections.defaultdict(list)
for s in os.listdir(S):
    if s.endswith('-stage') and 'CHECK' not in s and os.path.isdir(S+s+'/tree'):
        for p in P:
            if os.path.isfile(S+s+'/tree/'+p):I[p].append(s[:-6])
W=[p for p in P if p not in I];H=collections.defaultdict(list)
for m in sys.argv[2:] or ['g1-m21','g1-m15','g1-m01','g1-m18','g1-m10','g1-m07','g1-m16']:
    try:r=ask_mac.read(m,W) if W else {}
    except SystemExit as x:print(x);continue
    for p,v in r.items():
        if v:H[p].append((m,v.get('sha256','')[:12],v.get('mtimeMs',0)/1000))
open(sys.argv[1],'w',encoding='utf8').write(''.join(f"{p}\t{L[p].get('kind','')}\t{' '.join(f'{m}:{s}:'+time.strftime('%d.%H:%M',time.localtime(t)) for m,s,t in H[p]) or 'NOBODY'}\t{L[p].get('namedBy','')}\n" for p in W))
K=collections.Counter(('+'.join(sorted(m for m,_,_ in H[p])) or 'nobody')+('' if len({s for _,s,_ in H[p]})<2 else ', texts differ') for p in W)
print(f"list of {d['at'][11:16]}: {len(L)} names, {len(L)-len(P)} there by now, {len(I)} in waiting stages, {len(W)} in none");[print('  ',n,k) for k,n in K.most_common()]
