"""🧩️ What kind of change the clean edits (and new files) of a `bring-<m>` list are: the replaced words of an edit make its pattern, edits with the same pattern or written in the same burst belong to one step. Usage: change-kinds.py <m08> <b|a> [rows]"""
import collections,difflib,hashlib,json,os,re,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';m,k=sys.argv[1:3];n=int(sys.argv[3]) if len(sys.argv)>3 else 14;E=json.load(open(U+f'bring-{m}/{k}.json'));f=lambda t:time.strftime('%d. %H:%M:%S',time.localtime(t/1000))
E.sort(key=lambda e:e['writtenMs']);b=0;last=0
for e in E:
    if e['writtenMs']-last>20000: b+=1
    last=e['writtenMs'];e['burst']=b
BC=collections.Counter(e['burst'] for e in E)
def norm(l): return re.sub(r'\s+',' ',re.sub(r'\d+(\.\d+)?','#',l)).strip()
def kind(e):
    try:t=open(e['text'],'rb').read()
    except OSError:return'text missing',''
    if k=='a':
        s=t[:4000].decode(errors='replace');g='says it is generated' if re.search(r'generated|do not edit|nicht bearbeiten',s[:1500],re.I) else ''
        return g or 'no mark',''
    o=open(R+e['path'],'rb').read()
    if b'\0' in t or b'\0' in o: return 'binary',''
    if t.split()==o.split(): return 'only white space',''
    if e['path'].endswith('.json'):
        try:
            x,y=json.loads(o),json.loads(t)
            if x==y: return 'json: same data, other formatting',''
        except ValueError: pass
    A,B=o.decode(errors='replace').split('\n'),t.decode(errors='replace').split('\n')
    if len(A)>6000 or len(B)>6000: return 'very long file','%d to %d lines'%(len(A),len(B))
    A2,B2=collections.Counter(map(norm,A)),collections.Counter(map(norm,B));gone,came=sorted((A2-B2).elements()),sorted((B2-A2).elements())
    if not gone and not came: return 'only numbers or order',''
    w=lambda L:collections.Counter(x for l in L for x in re.findall(r'"[^"]{1,40}"\s*:|\w{3,}',l));P,Q=w(gone),w(came);a=sorted((P-Q))[:6];c=sorted((Q-P))[:6]
    return ('lines -%d +%d '%(len(gone),len(came)) if len(gone)+len(came)<=8 else 'larger change ')+'words -'+' '.join(a)+' +'+' '.join(c),(gone[0][:150] if gone else '-')+'  =>  '+(came[0][:150] if came else '-')
G=collections.defaultdict(list)
for e in E: x,y=kind(e);e['kind']=x;e['ex']=y;G[x].append(e)
big=[g for g in G.values() if len(g)>=20];mass=sum(map(len,big));burst=sum(BC[e['burst']]>=20 for e in E);both=sum(BC[e['burst']]>=20 or len(G[e['kind']])>=20 for e in E)
print(time.strftime('%T'),m,k,len(E),'files | same pattern in 20 or more files:',mass,'| written in a burst of 20 or more:',burst,'| either:',both,'| the rest, likely by hand:',len(E)-both)
for g in sorted(big,key=len,reverse=True)[:n]: e=g[len(g)//2];print(len(g),'x',g[0]['kind'][:150],'| from',f(min(x['writtenMs'] for x in g)),'to',f(max(x['writtenMs'] for x in g)),'|',collections.Counter('/'.join(x['path'].split('/')[2:6])[:60] for x in g).most_common(2));print('      e.g.',e['path'][-100:],'|',e['ex'][:310])
print('largest bursts:');
for q,c in BC.most_common(n):
    g=[e for e in E if e['burst']==q];print('  ',c,f(g[0]['writtenMs']),'to',f(g[-1]['writtenMs']),collections.Counter(os.path.splitext(e['path'])[1] for e in g).most_common(3),collections.Counter('/'.join(e['path'].split('/')[2:6])[:70] for e in g).most_common(2))
r=[e for e in E if BC[e['burst']]<20 and len(G[e['kind']])<20];print('by hand, by area:',collections.Counter('/'.join(e['path'].split('/')[:4])[:80] for e in r).most_common(10))
json.dump([{x:e[x] for x in('path','burst','kind','writtenMs')}|{'mass':BC[e['burst']]>=20 or len(G[e['kind']])>=20} for e in E],open(U+f'bring-{m}/{k}.kinds.json','w'),ensure_ascii=False)
