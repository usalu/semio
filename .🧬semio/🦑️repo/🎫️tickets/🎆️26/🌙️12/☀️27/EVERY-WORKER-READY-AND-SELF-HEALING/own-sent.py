"""📨️ Moves files that the machine itself has already sent in this size (its own journal names it) from its likely own list to the rest. Usage: own-sent.py <m08> <list prefix, e.g. m08b>"""
import collections,glob,json,os,sys
S=os.path.expanduser('~/.local/share/semio/');m,K=sys.argv[1:3];a=json.load(open(S+K+'-likely-own.json'));b=json.load(open(S+K+'-likely-rest.json'));F=a['files'];sent=collections.defaultdict(set)
for f in glob.glob(f'/Users/Shared/semio-store/v1/origins/g1-{m}/segments/*.jsonl'):
    if '/._' in f: continue
    for l in open(f,errors='replace'):
        try:d=json.loads(l)
        except ValueError: continue
        if d.get('path') in F: sent[d['path']].add(d.get('bytes'))
for p in list(F):
    if F[p][0] in sent[p]: b['files'][p]=F.pop(p)
for n,x in(('own',a),('rest',b)): json.dump(x,open(S+f'{K}-likely-{n}.json','w'),ensure_ascii=False)
c=collections.Counter('/'.join(p.split('/')[:4])[:80] for p in F);print(K,'likely own now',len(F),round(sum(v[0] for v in F.values())/1e6,1),'MB; rest',len(b['files']));[print(n,k) for k,n in c.most_common(12)]
