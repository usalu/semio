"""🦀️ How often the disk emergency took whole cache partitions in the last N hours, per machine, from the healers' public record: what the step `repository-partitions` freed (above 1 MiB) per collection, with the free disk before and after. Reads only. Usage: rust-cache-losses.py <hours>"""
import collections,glob,json,sys,time
since=time.time()*1000-36e5*float(sys.argv[1]);r=collections.defaultdict(list);seen=set();n=no=0
for f in glob.glob('/Users/Shared/semio-store/v1/fleet/heal/audit/*.jsonl'):
    for l in open(f,errors='replace'):
        if 'collect-disk' not in l:continue
        try:d=json.loads(l)
        except ValueError:continue
        if d['atMs']<since or d['outcome'] not in('done','failed'):continue
        t=json.dumps(d);n+=1;c=d.get('detail') or {};c=c.get('collect') or c
        if not isinstance(c,dict) or 'steps' not in c:no+=1;continue
        for s in c['steps']:
            if s['name']=='repository-partitions' and s['bytes']>2**20:r[d['peer']].append((d['atMs'],s['bytes'],c.get('freeBeforeBytes'),c.get('freeAfterBytes')))
print('collections ended',n,'without steps in the record',no);tot=0
for m in sorted(r):
    v=sorted(r[m]);b=sum(x[1] for x in v);tot+=b;print(m,len(v),'times',f'{b/2**30:.1f} GiB, largest {max(x[1] for x in v)/2**30:.1f}','|',' '.join(time.strftime('%d.%H:%M',time.localtime(x[0]/1000))+f'={x[1]/2**30:.1f}' for x in v)[:300])
print('sum',sum(map(len,r.values())),'times',f'{tot/2**30:.1f} GiB')
