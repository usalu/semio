"""📏 Guards against a base the machine had read but never written: for its edits judged clean or joined by the cursor rule, looks at every older version of the path in the journals and takes the one the machine's text is nearest to (fewest lines missing from it). Says for how many the cursor's head is also the nearest, and lists the others with the lines they would undo. Writes `<m>-nearest.json`. Usage: nearest-base.py <m12|m05> [path part]"""
import collections,glob,hashlib,json,os,sqlite3,sys,time,zlib
m=sys.argv[1];A=sys.argv[2] if len(sys.argv)>2 else '';L=os.path.expanduser('~/.local/share/semio/');U=L+'unsealed-2026-12-29/';S='/Users/Shared/semio-store/v1/';Q={}
if m=='m05':
    db=sqlite3.connect(L+'m05-unsent.sqlite');z=lambda s:(lambda r:zlib.decompress(r[0]) if r else None)(db.execute('select z from texts where sha256=?',(s,)).fetchone())
    for p,v,s,b in db.execute("select path,verdict,sha256,base from verdict where verdict in('clean','join') and path not like '%🎫️tickets%'").fetchall():
        if A in p: Q[p]=(v,b,z(s))
else:
    own={e['path']:e['text'] for e in json.load(open(U+f'bring-{m}/c.json'))}
    for o in json.load(open(U+f'bring-{m}/joined.json')):
        if o['state'] in('base-is-live','clean') and A in o['path']: Q[o['path']]=(o['state'],o['base'],open(own[o['path']],'rb').read())
E=collections.defaultdict(set);tm={}
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(f,'rb'):
        i=l.find(b'"path":"')
        if i<0: continue
        q=l[i+8:l.find(b'"',i+8)].decode(errors='replace')
        if q in Q:
            e=json.loads(l)
            for s in(e.get('sha256'),e.get('base')):
                if s: E[q].add(s)
            if e.get('sha256'): tm.setdefault((q,e['sha256']),int(e['hlc'][:13]))
X=lambda b:collections.Counter(x for x in(y.strip() for y in b.decode(errors='replace').split('\n')) if len(x)>3)
def blob(s): f=S+f'blobs/{s[:2]}/{s}';return open(f,'rb').read() if os.path.isfile(f) else None
C=collections.Counter();out=[]
for p,(v,b,t) in Q.items():
    if t is None: C[(v,'no text')]+=1;continue
    o=X(t);d={}
    for s in E[p]|({b} if b else set()):
        y=blob(s)
        if y is not None: w=X(y);d[s]=(sum((w-o).values())+sum((o-w).values()),sum((w-o).values()))
    if b not in d: C[(v,'base text missing')]+=1;continue
    n=min(d,key=lambda s:(d[s][0],s!=b))
    if d[n][0]>=d[b][0]: C[(v,'cursor head is the nearest')]+=1
    else:
        near=X(blob(n));head=X(blob(b));undo=[x for x in((head-near)-o)];C[(v,'an older version is nearer','undoes nothing' if not undo else 'would undo lines')]+=1;out.append({'path':p,'verdict':v,'cursor':b,'nearest':n,'distance':[d[b][0],d[n][0]],'undo':undo[:40]})
json.dump(out,open(U+f'{m}-nearest.json','w'),ensure_ascii=False,indent=0);print(time.strftime('%T'),m,A,len(Q));[print('  ',n,*k) for k,n in C.most_common()]
for o in sorted([o for o in out if o['undo']],key=lambda o:-len(o['undo']))[:8]: print('  ',o['verdict'],o['path'][-100:],o['distance'],len(o['undo']),o['undo'][:1])
