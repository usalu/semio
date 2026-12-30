import re,json,collections,ast
L=open('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/en1998-native-small-2.txt',encoding='utf8',errors='replace').read()
S='✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🧫️fixtures/'
def un(s): return json.loads(re.sub(r'\\u\{([0-9a-f]+)\}',lambda m:json.dumps(chr(int(m[1],16)))[1:-1],s))
def pair(name):
    a=L.index("thread 'unit::"+name); b=L.index('\n  left: ',a); c=L.index('\n right: ',b); return un(L[b+9:c]),un(L[c+9:L.index('\n',c+9)])
l,r=pair('golden_scene_matches'); com=open(S+'🏛️scene/🔣️.json',encoding='utf8').read()
print('left is committed',l.strip()==com.strip(),'right is committed',r.strip()==com.strip())
old,new=(json.loads(l),json.loads(r)) if l.strip()==com.strip() else (json.loads(r),json.loads(l))
print({k:(len(old[k]),len(new[k])) for k in old if isinstance(old[k],list)})
E={e['entity']['id']:e for e in old['entities']}; N={e['entity']['id']:e for e in new['entities']}
print('removed',sorted(set(E)-set(N)),'added',sorted(set(N)-set(E)))
st=lambda D:collections.Counter((e.get('utilisation') or {}).get('status') for e in D.values()); print(st(E),st(N))
ch=collections.Counter(); kinds=collections.defaultdict(list)
def walk(a,b,p,o):
    if type(a)!=type(b): o.append((p,a,b)); return
    if isinstance(a,dict):
        for k in set(a)|set(b): walk(a.get(k),b.get(k),p+'.'+k,o)
    elif isinstance(a,list):
        if len(a)!=len(b): o.append((p,len(a),len(b))); return
        for i,(x,y) in enumerate(zip(a,b)): walk(x,y,p+'[]',o)
    elif a!=b: o.append((p,a,b))
for k in E:
    if k in N:
        o=[]; walk(E[k],N[k],'',o)
        for p,a,b in o: ch[p]+=1; kinds[p].append((k,a,b))
for p,n in ch.most_common(40): print(n,p,[(k,str(a)[:70],str(b)[:70]) for k,a,b in kinds[p][:3]])
A={a['data'].get('id'):a for a in old['annotations']}; B={a['data'].get('id'):a for a in new['annotations']}
print('ann removed',set(A)-set(B),'added',set(B)-set(A)); o=[]
for k in A:
    if k in B: walk(A[k],B[k],k,o)
print(len(o),[(p,str(a)[:90],str(b)[:90]) for p,a,b in o[:14]])
o=[]; walk({k:v for k,v in old.items() if k not in('entities','annotations')},{k:v for k,v in new.items() if k not in('entities','annotations')},'',o); print(len(o),[(p,str(a)[:200],str(b)[:200]) for p,a,b in o[:10]])
print('=== si-1'); 
for D in (E,N): print(json.dumps(D['si-1'].get('utilisation'),ensure_ascii=False)[:600], D['si-1']['accessibleDetail'])
for k in ('tk-1','br-1:force','bldg-office:s1'): print(k,json.dumps(E[k].get('utilisation'))[:200],'|',json.dumps(N[k].get('utilisation'))[:200])
print('=== more'); print(set(map(str,N['bldg-office']['handles']))-set(map(str,E['bldg-office']['handles'])))
for i in 's1','s2','s3','s4': print(i,E['bldg-office:'+i]['utilisation']['checkId'],E['bldg-office:'+i]['utilisation']['ratio'],N['bldg-office:'+i]['utilisation']['checkId'],N['bldg-office:'+i]['utilisation']['ratio'])
s=collections.Counter()
for k in E:
    a,b=(E[k].get('utilisation') or {}),(N[k].get('utilisation') or {})
    if a.get('checkId')!=b.get('checkId'): s[(re.sub(r'\d','#',a.get('checkId') or '-'),re.sub(r'\d','#',b.get('checkId') or '-'))]+=1
print(s)
