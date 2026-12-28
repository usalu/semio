import json,glob,time,collections
import os;b=lambda x:(lambda q:q if os.path.exists(q) else (glob.glob(q+'*')or[None])[0])('/Users/Shared/semio-store/v1/blobs/'+x[:2]+'/'+x);M='g1-m10';A=time.mktime((2026,12,27,4,10,0,0,0,-1));Z=A+5400;L=collections.defaultdict(list);quiet=None;own=[]
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[-3]
    for l in open(f,encoding='utf8',errors='replace'):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get('path')or''
        if p.startswith(('.git/','.cache/')) or not e.get('hlc'):continue
        t=int(e['hlc'][:13])/1000;L[p].append((e['hlc'],o,e.get('sha256') if e['operation']=='put' else None,e.get('base')))
        if o==M and t<A:own.append(t)
quiet=max(own);print('silent since',time.strftime('%d %H:%M',time.localtime(quiet)));C=collections.Counter();D=[]
def R(s):
    try:return [x.strip() for x in open(b(s),encoding='utf8').read().split('\n') if x.strip()]
    except Exception:return None
for p,v in L.items():
    v.sort();w=[x for x in v if x[1]==M and A<=int(x[0][:13])/1000<Z]
    if not w or w[0][2] is None:continue
    w=w[0];e=[x for x in v if x[0]<w[0]];h=e[-1] if e else None;a=[x for x in e if int(x[0][:13])/1000<=quiet];a=a[-1] if a else None
    if not h or h[2] is None or h[2]==w[2]:continue
    C['changes an existing file']+=1
    if (w[3] or '')==h[2]:C['  names the head as base']+=1
    if a and a[2]==h[2]:C['  nobody else had changed it meanwhile']+=1;continue
    C['  somebody else HAD changed it meanwhile']+=1
    H,W,O=R(h[2]),R(w[2]),R(a[2]) if a and a[2] else []
    if H is None or W is None or O is None:C['    no text or no longer stored']+=1;continue
    k=set(O)|set(W);lost=[x for x in H if x not in k]
    C['    and it drops lines the others had added' if lost else '    and it keeps all their lines']+=1
    if lost:C['      of these with the head as base' if w[3]==h[2] else '      of these with another base or none']+=1;D.append((len(lost),p))
for k,n in C.items():print(n,k)
for n,p in sorted(D,reverse=True)[:8]:print('  ',n,'lines',p[-110:])
