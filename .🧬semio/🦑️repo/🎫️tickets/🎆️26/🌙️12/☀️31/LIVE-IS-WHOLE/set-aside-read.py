"""🗄️ For every text a Mac set aside (list and secured copies by worker-readiness), counts the lines that live lacks and, of these, the ones that stand in no version of that path in the store's journals: only those are work nobody else has seen. Reads local copies only, and only those whose sum is right (the folder first, then the store). Usage, from the checkout root: python3 -I set-aside-read.py <list.tsv> <folder of texts> [lines to show]"""
import collections,glob,hashlib,json,os,sys
tsv,folder=sys.argv[1:3];show=int(sys.argv[3]) if len(sys.argv)>3 else 0;S='/Users/Shared/semio-store/v1/';rows=[l.rstrip('\n').split('\t') for l in open(tsv,encoding='utf8')]
rows=[r for r in rows if len(r)>=5 and len(r[1])>=8 and all(c in '0123456789abcdef' for c in r[1])];paths={r[-1] for r in rows};sums=collections.defaultdict(set)
def walk(o):
    if isinstance(o,dict):
        p=o.get('path')
        if p in paths:
            for v in o.values():
                if isinstance(v,str) and len(v)==64:sums[p].add(v)
        for v in o.values():walk(v)
    elif isinstance(o,list):
        for v in o:walk(v)
keys=[json.dumps(p,ensure_ascii=False)[1:-1].encode() for p in paths]+[json.dumps(p)[1:-1].encode() for p in paths]
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(f,'rb'):
        if any(k in l for k in keys):walk(json.loads(l))
def lines(b):return [x.strip() for x in b.decode('utf8','replace').split('\n')]
good=lambda x:len(x)>3
for r in sorted(rows,key=lambda r:r[-1]):
    p=r[-1];c=[r[1]];data=next((d for d in(open(q,'rb').read() for q in(folder+'/'+r[1],S+'blobs/'+r[1][:2]+'/'+r[1]) if os.path.isfile(q)) if hashlib.sha256(d).hexdigest()==r[1]),None)
    if data is None:print('NO COPY WITH THIS SUM',r[1][:8],p);continue
    own=lines(data);live=set(lines(open(p,'rb').read())) if os.path.isfile(p) else set();seen=set();n=0
    for s in sums[p]-{c[0]}:
        q=S+'blobs/'+s[:2]+'/'+s
        if os.path.isfile(q):n+=1;seen|=set(lines(open(q,'rb').read()))
    lack=[x for x in own if good(x) and x not in live];new=[x for x in lack if x not in seen]
    print(r[0][-15:],r[1][:8],f'{len(lack)} lacking, {len(new)} in none of {n} versions',p[-105:])
    for x in new[:show]:print('      ',x[:200])
print(len(rows),'texts')
