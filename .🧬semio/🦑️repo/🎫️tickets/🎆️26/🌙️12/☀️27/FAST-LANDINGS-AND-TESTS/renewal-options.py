"""🧮 Replays today's changes of tool files against ways to renew less: by the clock, and with single import edges cut. Reads only. Usage: python3 -I renewal-options.py <HH:MM> <HH:MM>"""
import collections,glob,json,os,sys,time
R='/Users/ueli/Documents/semio/';B=R+'.🧬semio/🦑️repo/⚡️cache/implementation/';O='/Users/Shared/semio-store/v1/origins/'
at=lambda s:time.mktime(time.strptime('2026-12-28 '+s,'%Y-%m-%d %H:%M'));a,z=at(sys.argv[1]),at(sys.argv[2]);K=[]
for f in glob.glob(B+'*/current.json'):
    d=json.load(open(os.path.dirname(f)+'/'+json.load(open(f))['digest']+'.json',encoding='utf8'))
    if len(d['files'])>1000:K.append((d['entry'],{x['path']:[t for t in ((x.get('imports') or {}).values() if isinstance(x.get('imports'),dict) else x.get('imports') or []) if isinstance(t,str)] for x in d['files']}))
def left(entry,G,cut):
    def reach(c):
        s={entry};q=[entry]
        while q:
            p=q.pop()
            for t in G.get(p,()):
                if t in G and t not in s and not any(p.endswith(x) and t.endswith(y) for x,y in c):s.add(t);q.append(t)
        return s
    full=reach(());return reach(cut)|(set(G)-full)
rows=[];u=set().union(*(set(G) for _,G in K))
for m in os.listdir(O):
    for f in glob.glob(O+m+'/**/*.jsonl',recursive=True):
        if os.path.getmtime(f)<a:continue
        with open(f,'rb') as h:
            h.seek(max(0,os.path.getsize(f)-12_000_000))
            for l in h:
                try:r=json.loads(l)
                except ValueError:continue
                if not isinstance(r,dict) or 'hlc' not in r:continue
                t=int(r['hlc'].split('-')[0])/1000
                if a<=t<z and r.get('path') in u:rows.append((t,r['path'],m))
rows=sorted(set(rows))
def waves(rs):
    n=0;last=-1e9
    for t,*_ in rs:
        if t-last>=90:n+=1
        last=t
    return n
def clock(rs,minutes):return len({int(t//(minutes*60)) for t,*_ in rs})
print('kernels',len(K),'files in all together',len(u),'| changes',len(rows),'waves',waves(rows));[print(f'  clock {m} min:',clock(rows,m)) for m in (15,30,60)]
P='🔌️providers/🟦️.ts';E={'process registry -> plugin store provider':[(P,'🏪️store/📦️packaging/🔌️provider/🟦️.ts')],'plugin installation -> os package':[('🏪️store/📥️installation/🟦️.ts','💻️os/📦️packages/🟦️typescript/🟦️.ts')],'dashboard installation -> publication':[('🎛️dashboard/📦️installation/🟦️.ts','📤️publication/🟦️.ts')]}
for name,cut in E.items():
    keep=set().union(*(left(e,G,cut) for e,G in K));r=[x for x in rows if x[1] in keep];print(name,'| files left',len(keep),'of',len(u),'| waves',waves(r),'| clock 30:',clock(r,30))
prov=collections.Counter(t.split('/')[-4:][0] if 0 else t for e,G in K for p in G if p.endswith('🏃️process/'+P) for t in G[p]);print('imports of the process registry:');[print('  ',t[-110:]) for t in prov]
print('waves after the last landing files only from people:',sum(1 for x in rows if x[2]!='g1-server'))
if len(sys.argv)>3:
    INNER=('🧰️framework/🛍️products/🦑️repo/','🧰️framework/🔨️modules/🏃️process/','🧰️framework/🔨️modules/🧬️schema/','🧰️framework/🔨️modules/📁️filesystem/','🧰️framework/🔨️modules/⚙️runtime/');inner=lambda p:p.startswith(INNER) or p.endswith('package.json') or '/' not in p
    out=[r for r in rows if not inner(r[1])];ins=[r for r in rows if inner(r[1])];man=[r for r in ins if r[1].endswith('package.json')]
    print('changes inside',len(ins),'(manifests',len(man),') outside',len(out),'| waves if the tools held only the inside:',waves(ins),'| without manifests too:',waves([r for r in ins if not r[1].endswith('package.json')]))
    edges=collections.defaultdict(set)
    for e,G in K:
        for p,ts in G.items():
            if p.startswith(INNER):
                for t in ts:
                    if t in G and not inner(t):edges[p].add(t)
    print('files of the inside that import something outside:',len(edges),'edges',sum(map(len,edges.values())));gain=collections.Counter()
    def cutfile(p):
        keep=set()
        for e,G in K:
            H=dict(G)
            if p in H:H[p]=[t for t in H[p] if inner(t)]
            keep|=left(e,H,())
        return keep
    top=sorted(edges,key=lambda p:-len(edges[p]))
    allcut=set()
    for e,G in K:
        H={p:([t for t in ts if inner(t)] if p in edges else ts) for p,ts in G.items()};s={e};q=[e]
        while q:
            x=q.pop()
            for t in H.get(x,()):
                if t in H and t not in s:s.add(t);q.append(t)
        allcut|=s
    print('files reached when all of these edges are cut:',len(allcut),'of',len(u))
    target=collections.Counter('/'.join(t.split('/')[:4]) for v in edges.values() for t in v);print('to:',[(k[-46:],n) for k,n in target.most_common(12)]);frm=collections.Counter('/'.join(p.split('/')[:6]) for p in edges);print('from:',[(k[-60:],n) for k,n in frm.most_common(12)])
    P1=[json.loads(l) for l in open(B+'421345dbf2f90e64/promotions.jsonl')];pub=[r['atMs']/1000 for r in P1 if a<=r['atMs']/1000<z];T=lambda t:time.strftime('%H:%M',time.localtime(t))
    print('publications of the hub:',len(pub),[T(t) for t in pub])
    w=[]
    for r in rows:
        if w and r[0]-w[-1][-1][0]<90:w[-1].append(r)
        else:w.append([r])
    kind=collections.Counter(('hub only' if {x[2] for x in g}=={'g1-server'} else 'people only' if 'g1-server' not in {x[2] for x in g} else 'both') for g in w);print('waves by',dict(kind))
    nm=lambda r:not r[1].endswith('package.json');print('waves without manifests',waves([r for r in rows if nm(r)]),'| without outside files',waves(ins),'| waves of manifests alone',sum(all(not nm(x) for x in g) for g in w),'| waves of outside files alone',sum(all(not inner(x[1]) for x in g) for g in w))
    for m in (30,60):
        S={int(t//(m*60)) for t,*_ in rows if 1};print('clock',m,'without manifests',clock([r for r in rows if nm(r)],m))
