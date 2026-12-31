import json,time,os,collections
D='.cache/b/p/m/fleet/cache-server/v1/.retention/';A='.cache/b/p/m/fleet/cache-server/v1/main/ac/'
now=time.time()*1000;lo=now-24*3600e3
ages=collections.defaultdict(list);n=collections.Counter();keys={};unread=collections.Counter();earliest=1e18
for f in ('evictions.jsonl.1','evictions.jsonl'):
    for l in open(D+f,errors='replace'):
        if '"kind":"drop"' not in l:continue
        try:x=json.loads(l)
        except ValueError:continue
        earliest=min(earliest,x['atMs'])
        if x['atMs']<lo or '/ac/' not in x['key']:continue
        r=x['reason'];a=x.get('ageMs') or 0
        period='to 09:00' if time.localtime(x['atMs']/1000).tm_hour<9 and x['atMs']<now-12*3600e3 else 'after 09:00'
        ages[(period,r)].append(a/60000);n[(period,r)]+=1;keys[x['key']]=(x['atMs'],r)
        if x.get('lastReadMs') is None or abs(x['lastReadMs']-a)<2000: unread[(period,r)]+=1
print('record starts',time.strftime('%d %H:%M',time.localtime(earliest/1000)))
for k in sorted(n):
    a=sorted(ages[k]);print(k,n[k],'age at drop min p10/p50/p90',*[round(a[int(len(a)*q)],1) for q in (.1,.5,.9)],'not read after store',unread[k])
back=sum(1 for k in keys if os.path.exists(A+k.split('/')[-2]+'/'+k.split('/')[-1]))
print('distinct ac keys dropped',len(keys),'present again now',back)
