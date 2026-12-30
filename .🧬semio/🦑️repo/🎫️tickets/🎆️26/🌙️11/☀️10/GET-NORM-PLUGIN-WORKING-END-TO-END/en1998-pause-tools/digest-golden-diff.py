"""🔎️ Traces every changed digest of compliant_de_office to the fields that changed in the golden scene, which holds the same building."""
import re,json,collections
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/'
S='✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🧫️fixtures/'
L=open(T+'🗑️generated/en1998-native-small-2.txt',encoding='utf8',errors='replace').read()
def un(s): return json.loads(re.sub(r'\\u\{([0-9a-f]+)\}',lambda m:json.dumps(chr(int(m[1],16)))[1:-1],s))
def pair(name,committed):
    a=L.index("thread 'unit::"+name); b=L.index('\n  left: ',a); c=L.index('\n right: ',b)
    l,r=un(L[b+9:c]),un(L[c+9:L.index('\n',c+9)]); text=open(S+committed,encoding='utf8').read()
    assert (l.strip()==text.strip())!=(r.strip()==text.strip()),'one side is the committed file'
    return (l,r) if l.strip()==text.strip() else (r,l)
rows=lambda t:{x.split('|')[0]:x.split('|') for x in t.strip().split('\n') if not x.startswith('annotation|')}
a,b=pair('golden_digests','compliant_de_office.txt'); ta,tb=a,b; a,b=rows(a),rows(b)
print('digests',len(a),len(b),'removed',set(a)-set(b),'added',set(b)-set(a),'annotations equal',[x for x in ta.split('\n') if x.startswith('annotation|')]==[x for x in tb.split('\n') if x.startswith('annotation|')])
changed=[k for k in a if k in b and a[k]!=b[k]]; print('changed',len(changed),'unchanged',[k for k in a if k not in changed])
so,sn=map(json.loads,pair('golden_scene','🏛️scene/🔣️.json')); O={e['entity']['id']:e for e in so['entities']}; N={e['entity']['id']:e for e in sn['entities']}
print('same hash as in the scene: old',sum(O.get(k,{}).get('contentHash')==a[k][3] for k in changed),'new',sum(N.get(k,{}).get('contentHash')==b[k][3] for k in changed),'not in scene',[k for k in changed if k not in N])
def walk(x,y,p,o):
    if type(x)!=type(y): o.append((p,x,y))
    elif isinstance(x,dict): [walk(x.get(k),y.get(k),p+'.'+k,o) for k in sorted(set(x)|set(y))]
    elif isinstance(x,list) and len(x)==len(y): [walk(u,v,p+'[]',o) for u,v in zip(x,y)]
    elif x!=y: o.append((p,x,y))
g=collections.defaultdict(list)
for k in changed:
    if k in O and k in N:
        o=[]; walk(O[k],N[k],'',o)
        for p,x,y in o:
            if p!='.contentHash': g[(k.split(':')[-1].rstrip('0123456789').rstrip('-0123456789'),p)].append((k,x,y))
for (kind,p),v in sorted(g.items()): print(len(v),kind,p,'|',v[0][0],'|',str(v[0][1])[:230],'->',str(v[0][2])[:230])
print('=== storey shear against the second order factor 1/(1-theta), theta = ratio of the P-delta row x theta_max')
for i in '1234':
    s,b='bldg-office:s'+i,'bldg-office:s'+i+':shear-block'; r=lambda D,k:D[k]['utilisation']['ratio']
    amp=lambda x,m:1/(1-x*m) if x*m>0.1 else 1
    print('s'+i,N[b]['utilisation']['checkId'],r(O,b),r(N,b),'found',round(r(N,b)/r(O,b),6),'expected',[(m,round(amp(r(N,s),m)/amp(r(O,s),m),6)) for m in (0.1,0.2,0.3)])
print('statuses',collections.Counter((O[k]['utilisation'] or {}).get('status','-')+'>'+(N[k]['utilisation'] or {}).get('status','-') for k in changed))
print('new fails',[k for k in N if (N[k].get('utilisation') or {}).get('status')=='fail'])
