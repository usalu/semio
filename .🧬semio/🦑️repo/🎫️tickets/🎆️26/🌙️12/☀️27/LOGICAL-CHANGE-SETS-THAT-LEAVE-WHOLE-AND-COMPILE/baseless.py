"""baseless.py: replays all journals by clock and counts puts without a base onto a path that already has another content."""
import json,glob,time,collections
L=[]
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[-3]
    for l in open(f,encoding='utf8',errors='replace'):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get('path')or''
        if p.startswith('.git/') or p.startswith('.cache/') or not e.get('hlc'):continue
        L.append((e['hlc'],o,p,e.get('operation'),e.get('sha256'),e.get('base'),e.get('kind')))
L.sort(key=lambda x:x[0]);H={};S=collections.defaultdict(list);C=collections.Counter();D=collections.Counter();O=collections.Counter();R=[]
since=time.time()-7*86400
for h,o,p,op,s,b,k in L:
    if op=='delete':S[p].append(None);H[p]=(None,h,o);continue
    if op!='put':continue
    c=H.get(p);n=int(h[:13])/1000>since
    if n:
        C['puts']+=1
        if not b:
            C['no base']+=1
            if c is None:C['  new path']+=1
            elif c[0] is None:C['  after a delete']+=1
            elif c[0]==s:C['  same content']+=1
            else:
                C['  over another content']+=1;D[time.strftime('%d',time.localtime(int(h[:13])/1000))]+=1;O[o]+=1
                C['    content already seen on this path' if s in S[p] else '    new content']+=1
                C['    head from the same machine' if c[2]==o else '    head from another machine']+=1
                C['    kind '+str(k)]+=1
                if s not in S[p] and c[2]!=o:R.append((h,o,p,s,c[0],c[2]))
    S[p].append(s);H[p]=(s,h,o)
for k,v in C.items():print(v,k)
print('per day',dict(D));print('per machine',O.most_common(12));print('new content over another machine\'s head:',len(R),'today',sum(time.strftime('%d',time.localtime(int(r[0][:13])/1000))=='27' for r in R))
json.dump(R,open('/private/tmp/claude-501/s/608961672452/scratchpad/baseless.json','w'))
b=lambda x:(glob.glob('/Users/Shared/semio-store/v1/blobs/'+x[:2]+'/'+x+'*')or[None])[0]
Q=collections.Counter()
for h,o,p,s,c,co in R[-600:]:
    a,z=b(s),b(c)
    if not a or not z:Q['bytes gone']+=1;continue
    try:x,y=set(open(z,encoding='utf8').read().split('\n')),set(open(a,encoding='utf8').read().split('\n'))
    except Exception:Q['no text']+=1;continue
    Q['drops no line of the head' if x<=y else 'drops lines of the head']+=1
print('of the newest',len(R[-600:]),dict(Q))
