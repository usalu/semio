"""➕ For replaced texts that clash with live: only the lines the lost text had added to its own base and that stand nowhere in live's file, blanks aside. Reads only. Usage, from the checkout root: python3 -I what-the-lost-text-added.py <list.tsv> <joins.json> <first> <last> [lines each]"""
import glob,json,sys
W='/Users/Shared/semio-store/v1/';P=lambda s:(glob.glob(W+'blobs/'+s[:2]+'/'+s+'*') or [None])[0];g=lambda s:open(P(s),encoding='utf8',errors='replace').read().split('\n');q=lambda x:''.join(x.split())
L={(c[0],c[7]):c for c in(l.rstrip('\n').split('\t') for l in open(sys.argv[1],encoding='utf8')) if len(c)>7};B={};want={c[5] for c in L.values()}
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        if '"base"' not in l:continue
        r=json.loads(l)
        if r.get('sha256') in want and r.get('base'):B.setdefault((r['path'],r['sha256']),r['base'])
O=[o for o in json.load(open(sys.argv[2],encoding='utf8')) if o[0]=='clashes'];O.sort(key=lambda o:(('🧪️' in o[7] or '.test.' in o[7] or o[7].endswith(('.json','.toml'))),o[7]))
N=int(sys.argv[5]) if len(sys.argv)>5 else 14
for i,o in enumerate(O[int(sys.argv[3]):int(sys.argv[4])],int(sys.argv[3])):
    c=L[o[4],o[7]];b=c[4] if len(c[4])==64 and P(c[4]) else B.get((c[7],c[5]));base={q(x) for x in g(b)} if b and P(b) else set();v=''.join(q(x) for x in open(c[7],encoding='utf8',errors='replace').read().split('\n'));add=[x.strip() for x in g(c[5]) if len(q(x))>3 and q(x) not in base and q(x) not in v]
    print(f'\n### {i} {o[4]} {o[5]} over {o[6]} {c[7][-92:]} | added and absent {len(add)}');print('\n'.join('  '+x[:210] for x in add[:N]))
