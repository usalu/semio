import glob,json,collections,time,re,sys
now=time.time()*1000
hours=float(sys.argv[1]) if len(sys.argv)>1 else 24
cut=now-hours*3.6e6
area=collections.Counter();abytes=collections.Counter();byhour=collections.Counter();origin=collections.Counter()
T="🎫️tickets"
def cls(p):
    parts=p.split('/')
    if parts[0]=='.git':return 'git:'+('/'.join(parts[1:2]) or '.')
    if parts[0]=='.🧬semio' and len(parts)>2 and parts[2]==T:
        rest=parts[3:]
        if '🗑️generated' in rest or '🗑generated' in rest:return 'ticket:generated'
        if '🧰️scripts' in rest:
            i=rest.index('🧰️scripts');sub=rest[i+2:i+3]
            if sub and sub[0].startswith('proof'):return 'ticket:scripts-proof'
            return 'ticket:scripts-other'
        return 'ticket:other(reports,inputs)'
    if parts[0]=='.🧬semio':return 'semio:'+(parts[1] if len(parts)>1 else '')
    for i,x in enumerate(parts):
        if x in('node_modules','target','dist','.nx','.cache','.vite','bazel-out','test-results','coverage') or x.startswith('target'):return 'build:'+x
    if parts[0].startswith('.'):return 'dot:'+parts[0]
    return 'source:'+parts[0]
rows=[]
for f in glob.glob('*/segments/[0-9]*.jsonl'):
    o=f.split('/')[0]
    for l in open(f,encoding='utf8'):
        try:e=json.loads(l)
        except:continue
        t=int(e['hlc'][:13])
        if t<cut:continue
        c=cls(e['path']);area[c]+=1;abytes[c]+=e.get('bytes',0) or 0;byhour[int((t-cut)//3.6e6)]+=1;origin[o]+=1
        rows.append((c,e['path'],e.get('bytes',0) or 0))
tot=sum(area.values());tb=sum(abytes.values())
print('window h',hours,'events',tot,'bytes',tb,'per hour',tot/hours,tb/hours)
for c,n in area.most_common(40):print(f'{n:7d} {n/hours:8.1f}/h {abytes[c]/hours/1024:10.1f} KiB/h {c}')
print('origins',origin.most_common())
print('byhour',[byhour[i] for i in range(int(hours))])
d=collections.Counter()
for c,p,b in rows:
    parts=p.split('/');d['/'.join(parts[:6] if c.startswith('ticket') else parts[:3])]+=1
print('top dirs');
for k,n in d.most_common(25):print(n,k)
