import json,glob,sys,datetime,collections,os
store='/Users/Shared/semio-store/v1/origins'
since=int(datetime.datetime(2026,12,17).timestamp()*1000)
paths=collections.defaultdict(list)
for f in sorted(glob.glob(store+'/*/segments/*.jsonl')):
    for l in open(f,errors='replace'):
        if '"path":".git/' in l or '"path":".cache/' in l: continue
        try: r=json.loads(l)
        except Exception: continue
        paths[r['path']].append((r['hlc'],r['operation'],r.get('sha256'),r.get('base'),r.get('reassert') or r.get('kind')=='reassert'))
out=[]
for p,ev in paths.items():
    ev.sort()
    seen=[]
    for i,(h,op,sha,base,rea) in enumerate(ev):
        ms=int(h.split('-')[0])
        if op=='put' and ms>=since and base is None and i>0 and not rea:
            before=[e for e in ev[:i] if e[1]=='put']
            if not before: continue
            head=ev[i-1]
            if head[1]!='put' or head[2]==sha: continue
            older=[e for e in before if e[2]==sha]
            if older:
                out.append((h,p,sha,head[2],head[0],ev[-1][0]==h,ev[-1][0],ev[-1][2]))
out.sort()
json.dump(out,open(os.path.dirname(os.path.abspath(__file__))+'/🗑️generated-blind-stale.json' if False else '/tmp/claude-501/blind.json','w'))
byo=collections.Counter(h.split('-',2)[2] for h,*_ in out)
print(len(out),byo)
for h,p,sha,head,hh,live,lh,lsha in out:
    ms=int(h.split('-')[0]);print(datetime.datetime.fromtimestamp(ms/1000).strftime('%m-%d %H:%M:%S'),h,'LIVE' if live else 'superseded',sha[:8],'replaced',head[:8],p)
