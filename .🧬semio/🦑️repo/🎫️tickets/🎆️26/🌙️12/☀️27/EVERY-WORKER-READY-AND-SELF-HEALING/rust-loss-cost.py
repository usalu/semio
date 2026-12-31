"""💸️ What was compiled in the two hours before and after each time the disk emergency took more than 1 GiB of cache partitions (last 48 h), from the metric rings of the machines: units compiled there, and units brought back from the local and the fleet cache. Reads only. It shows a course in time, not a cause."""
import glob,json,struct,time
since=time.time()*1000-48*36e5;L={}
for f in glob.glob('/Users/Shared/semio-store/v1/fleet/heal/audit/*.jsonl'):
    for l in open(f,errors='replace'):
        if 'repository-partitions' not in l:continue
        try:d=json.loads(l)
        except ValueError:continue
        c=d.get('detail') or {};c=c.get('collect') or c
        if d['atMs']<since or not isinstance(c,dict) or 'steps' not in c:continue
        s=sum(x['bytes'] for x in c['steps'] if x['name']=='repository-partitions')
        if s>2**30:L.setdefault(d['peer'],[]).append((d['atMs']/1000,s))
def ring(m):
    b=open(f'/Users/Shared/semio-store/v1/origins/{m}/metrics/t3.ring','rb').read();v,step,slots,k,tl,sb,off=struct.unpack_from('<7I',b,4);N=b[64:64+tl].decode().split('\n');I=[N.index('build.units.'+n) if 'build.units.'+n in N else None for n in('compiled','restored.local','restored.fleet')];R=[]
    for s in range(slots):
        a=off+s*sb;at=struct.unpack_from('<Q',b,a)[0]
        if at:R.append((at/1000,[struct.unpack_from('<Idddd',b,a+8+i*36)[3] if i is not None else 0 for i in I]))
    return R
tot=[0]*6;k=0
for m in sorted(L):
    try:R=ring(m)
    except OSError:continue
    part=lambda a,b:[round(sum(r[1][i] for r in R if a<=r[0]<b)) for i in range(3)]
    for at,s in sorted(L[m]):
        x,y=part(at-7200,at),part(at,at+7200)
        if sum(x)+sum(y)>50:k+=1;tot=[p+q for p,q in zip(tot,x+y)];print(m[3:],time.strftime('%d.%H:%M',time.localtime(at)),f'{s/2**30:.1f} GiB | before: compiled {x[0]}, local {x[1]}, fleet {x[2]} | after: compiled {y[0]}, local {y[1]}, fleet {y[2]}')
print('losses over 1 GiB',sum(map(len,L.values())),'with any building around them',k,'| before',tot[:3],'after',tot[3:])
