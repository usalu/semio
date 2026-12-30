"""🧬️ Joins the clashing json files of the norm package by their data instead of their lines: base, live and m08 as trees; a leaf both changed differently stays a clash; lists join by `id` where every item has one, else only when one side left them alone. Written in live's own way (indent 2, live's spelling of numbers); where live's text does not come out byte for byte from that writer but m08's does, m08's way; where neither does, it stays a clash. Usage: norm-clashes.py [write]"""
import collections,hashlib,json,os,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/m08-bring-norm-stage/');B=lambda s:f'/Users/Shared/semio-store/v1/blobs/{s[:2]}/{s}';J={r['path']:r for r in json.load(open(U+'m08.judged.json')) if '📕️norm' in r['path']};H=json.load(open(S+'held.json'));M=json.load(open(S+'stage.json'));N=object()
class Clash(Exception): pass
def join(b,l,m,w=''):
    if m==b and type(m) is type(b) or m is b: return l
    if l is N and b is None and m is None: return N
    if l==b: return m
    if l==m: return l
    if l is N and b is None: return m
    if m is N: raise Clash(w+': m08 removed, live changed')
    if l is N: raise Clash(w+': live removed, m08 changed')
    if isinstance(l,dict) and isinstance(m,dict):
        b=b if isinstance(b,dict) else {};o={};K=list(m)
        for k in l:
            if k not in m: K.append(k)
        for k in K:
            v=join(b.get(k,N),l.get(k,N),m.get(k,N),w+'/'+k)
            if v is not N: o[k]=v
        return o
    if isinstance(l,list) and isinstance(m,list) and isinstance(b,list):
        if all(isinstance(x,dict) and 'id' in x for x in l+m+b):
            i=lambda q:{x['id']:x for x in q};bi,li,mi=i(b),i(l),i(m)
            if len(li)==len(l) and len(mi)==len(m) and len(bi)==len(b):
                return [v for k in [x['id'] for x in m]+[x['id'] for x in l if x['id'] not in mi] for v in [join(bi.get(k,N),li.get(k,N),mi.get(k,N),w+'/'+str(k))] if v is not N]
        if len(l)==len(m)==len(b): return [join(x,y,z,w+f'/{n}') for n,(x,y,z) in enumerate(zip(b,l,m))]
    raise Clash(w+': both changed')
def style(v,l):
    if isinstance(v,float) and v==int(v) and ints and abs(v)<1e15: return int(v)
    if isinstance(v,dict): return {k:style(x,l) for k,x in v.items()}
    if isinstance(v,list): return [style(x,l) for x in v]
    return v
out=lambda v,e:json.dumps(v,indent=2,ensure_ascii=False)+e
c=collections.Counter();left=[];why=collections.Counter();drop=0
for e in H['clash']:
    p=e['path'];j=J[p];l=open(R+p,'rb').read()
    if not p.endswith('.json'): c['not json: '+os.path.splitext(p)[1]]+=1;left.append(e);continue
    if hashlib.sha256(l).hexdigest()!=e['live']: c['live moved']+=1;left.append(e);continue
    try: bt,lt,mt=(json.loads(x) for x in(open(B(j['base']),'rb').read(),l,open(e['text'],'rb').read()))
    except (ValueError,OSError): c['not readable']+=1;left.append(e);continue
    t=l.decode();end='\n' if t.endswith('\n') else '';ints='.0,' not in t and '.0\n' not in t
    how='live'
    if out(lt,end)!=t:
        q=open(e['text']).read();end='\n' if q.endswith('\n') else '';ints='.0,' not in q and '.0\n' not in q;how='m08'
        if out(mt,end)!=q: c['neither text has the plain form']+=1;left.append(e);continue
    try: v=join(bt,lt,mt)
    except Clash as x: c['real clash']+=1;why[str(x).split('/')[-1]]+=1;left.append(e);continue
    c['joined by data, written like '+how]+=1
    if 'write' in sys.argv: d=S+'tree/'+p;os.makedirs(os.path.dirname(d),exist_ok=True);open(d,'w').write(out(style(v,None),end));M['bases'][p]=e['live']
print(time.strftime('%T'),len(H['clash']),dict(c));print('real clashes at:',why.most_common(14));print('left, by folder:',collections.Counter('/'.join(e['path'].split('/')[2:5])[:60]+' '+os.path.splitext(e['path'])[1] for e in left).most_common(12))
if 'write' in sys.argv: json.dump(M,open(S+'stage.json','w'),ensure_ascii=False,indent=1);H['clash']=left;json.dump(H,open(S+'held.json','w'),ensure_ascii=False);print('stage has',len(M['bases']))
