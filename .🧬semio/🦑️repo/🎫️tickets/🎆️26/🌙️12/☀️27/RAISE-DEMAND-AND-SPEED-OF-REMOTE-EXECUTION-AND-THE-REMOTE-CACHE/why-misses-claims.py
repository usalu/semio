import json,os,re,collections,time
V='.cache/b/p/m/fleet/cache-server/v1/'
first={};owners={};sets=collections.Counter();t=collections.Counter();ats=[]
for l in open(V+'claims.jsonl',errors='replace'):
    try:x=json.loads(l)
    except ValueError:continue
    t[x.get('t')]+=1
    if x.get('t')!='set':continue
    a=x['address'].split('\0');k=(a[0],a[2]);ats.append(x['at'])
    g=x.get('grantedMs',x['at'])
    if k not in first or g<first[k][0]:first[k]=(g,x['owner'].split('|')[0],x.get('expectedMs'))
    sets[(k,x.get('grantedMs'))]+=1
print('events',dict(t),'span',time.strftime('%H:%M',time.localtime(min(ats)/1000)),time.strftime('%H:%M',time.localtime(max(ats)/1000)),'distinct keys claimed',len(first),'grants',len({(k,g) for k,g in sets}))
rep=collections.Counter(collections.Counter(k for k,g in sets).values());print('grants per key',sorted(rep.items()))
now=time.time()
res=collections.Counter();delay=[];kinds=collections.Counter();byo=collections.defaultdict(collections.Counter)
for (ns,key),(g,o,exp) in first.items():
    p=f'{V}{ns}/ac/{key[:2]}/{key}'
    try:s=os.stat(p)
    except OSError:res['not stored now']+=1;kinds[('absent',exp)]+=1;byo[o]['absent']+=1;continue
    b=open(p,'rb').read(200000)
    k='project-inference' if b'"project-inference"' in b else 'closure' if b'closure-' in b else 'unit' if b'unit.json' in b else 'graph-other' if b'"kind"' in b else 'other'
    d=s.st_mtime-g/1000
    kinds[(k,'stored')]+=1;byo[o][k]+=1
    if d<-5:res['was already there']+=1
    else:res['stored after the claim']+=1;delay.append(d)
print(dict(res))
delay.sort()
if delay: print('delay s p10 p50 p90 max',*[round(delay[int(len(delay)*q)]) for q in (.1,.5,.9)],round(delay[-1]))
print(kinds.most_common(14))
print({o:dict(c) for o,c in sorted(byo.items())})
