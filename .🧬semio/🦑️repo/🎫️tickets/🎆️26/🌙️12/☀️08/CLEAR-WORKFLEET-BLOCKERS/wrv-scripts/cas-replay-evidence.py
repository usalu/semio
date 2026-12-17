import glob,json,collections,time,sys
def loc(h,m):return int(time.mktime((2026,12,15,h,m,0,0,0,0))*1000)
def load():
    ev=collections.defaultdict(list)
    for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
        o=f.split('/')[-3]
        for l in open(f,errors='replace'):
            try:j=json.loads(l)
            except Exception:continue
            if j.get('operation') in('put','delete') and 'path' in j:
                ev[j['path']].append((j['hlc'],o,j.get('sha256') if j['operation']=='put' else None,j.get('base'),j['operation'],bool(j.get('reassert'))))
    return ev
ms=lambda h:int(h.split('-')[0]);T=lambda h:time.strftime('%H:%M:%S',time.localtime(ms(h)/1000))
ev=load()
def show(label,paths,a,b):
    print('##',label)
    for p in paths:
        e=sorted(ev[p]);rows=[x for x in e if a<=ms(x[0])<=b]
        if not rows:continue
        print(' ',p[-70:])
        prev=None
        for i,x in enumerate(e):
            if not(a<=ms(x[0])<=b):continue
            pred=e[i-1] if i>0 else None
            ps=pred[2][:6] if pred and pred[2] else None
            print('    ',T(x[0]),x[1],x[4],(x[2] or '-')[:6],'base',(x[3] or '-')[:6],'pred',ps,'by',pred[1] if pred else None,'R' if x[5] else '')
which=sys.argv[1]
if which=='liv':
    keys=['🚧️faults/🦀️.rs','supervise','🔨️modules/🤝️shared-worktree/📒️journal/📦️packages/🦀️rust/Cargo.toml','🏃️daemon/📦️packages/🦀️rust/Cargo.toml','⚙️engine/📦️packages/🦀️rust/Cargo.toml']
    paths=[p for p in ev if any(k in p for k in keys[:1]+keys[2:]) or ('supervise' in p and p.endswith('🦀️.rs'))]
    show('LIV six sites 16:50-17:20',sorted(paths),loc(16,50),loc(17,20))
else:
    paths=[p for p in ev if '🚢️fleet-status' in p]
    show('SSH fleet-status 17:30-18:15',sorted(paths),loc(17,30),loc(18,15))
