"""waves.py: finds machines that were silent for 12 hours or more and then sent 150 entries or more within an hour, and says what those entries did."""
import json,glob,os,time,collections
L=[]
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[-3]
    for l in open(f,encoding='utf8',errors='replace'):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get('path')or''
        if p.startswith(('.git/','.cache/')) or not e.get('hlc'):continue
        L.append((e['hlc'],o,p,e.get('operation'),e.get('sha256'),e.get('base')))
L.sort(key=lambda x:x[0]);T=lambda h:int(h[:13])/1000;B=collections.defaultdict(list)
for x in L:B[x[1]].append(T(x[0]))
W=[]
for o,t in B.items():
    if o=='g1-server':continue
    for i in range(1,len(t)):
        if t[i]-t[i-1]>43200:
            n=sum(1 for y in t[i:i+60000] if y<t[i]+3600)
            if n>=150:W.append((t[i],o,(t[i]-t[i-1])/3600,n))
held=collections.defaultdict(set)
for l in open('/Users/ueli/Documents/semio/.cache/f/held-stale.jsonl',encoding='utf8',errors='replace'):
    try:r=json.loads(l)
    except Exception:continue
    held[r['origin']].add(r['hlc'])
print(len(L),'entries;',len(W),'waves')
H={};S=collections.defaultdict(set);C=collections.defaultdict(collections.Counter);D={}
for w in W:D.setdefault(w[1],[]).append(w)
back=collections.defaultdict(dict)
for h,o,p,op,s,b in L:
    c=H.get(p);t=T(h);k=next((w for w in D.get(o,[]) if w[0]<=t<w[0]+3600),None)
    if k:
        K=C[k]
        if h in held[o]:K['held by the hub']+=1
        if op=='delete':K['delete of a live file' if c and c[0] else 'delete of nothing']+=1
        elif c is None:K['new path']+=1
        elif c[0] is None:K['brings back a deleted file']+=1
        elif c[0]==s:K['same content']+=1
        else:
            K[('no base' if not b else 'base = head' if b==c[0] else 'other base')+(', OLDER content' if s in S[p] else ', new content')]+=1
    if op=='put':S[p].add(s);H[p]=(s,o)
    else:H[p]=(None,o)
for w in sorted(W):print('\n',time.strftime('%d %b %H:%M',time.localtime(w[0])),w[1],'silent %.0f h,'%w[2],w[3],'entries in the first hour');[print('     ',v,k) for k,v in C[w].most_common()]
print(time.strftime('%T'))
