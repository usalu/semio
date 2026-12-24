import re,collections
P='✏️s/🔌️plugins/'; donor=open(P+'🗒️note/🗿️artifacts/🗒️note/Cargo.lock').read()
def blocks(t):
    d=collections.defaultdict(list)
    for m in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"\n.*?(?=\n\[\[package\]\]|\Z)',t,re.S): d[m[1]].append((m[2],m[0].rstrip('\n')))
    return d
D=blocks(donor); n='semio-s-artifact-stdio-semio-drawing-pdf-export'; host='semio-s-artifact-stdio-semio-drawing-export'
deps=lambda b:re.findall(r'^ "([^"]+)",$',b,re.M)
for l in ['🎥️shooting/🏭️bridge','📏️layout/🏭️bridge','📏️layout/🗿️artifacts/📏️layout','🖍️draw/🗿️artifacts/🖍️drawing','🖨️raster/🗿️artifacts/🖨️raster']:
    p=P+l+'/Cargo.lock'; t=open(p).read(); T=blocks(t); new={}; ext=[]; todo=[n]; amb=[]
    while todo:
        x=todo.pop(); nm=x.split(' ')[0]
        if nm in new: continue
        if nm in T:
            if len(T[nm])>1 and ' ' not in x or len(T[nm])==1 and ' ' in x: amb.append(x)
            continue
        c=[b for v,b in D[nm] if ' ' not in x or v==x.split(' ')[1]]
        if len(c)!=1: amb.append(x); continue
        if 'source =' in c[0]: ext.append(nm)
        new[nm]=c[0]; todo+=deps(c[0])
    print(l,'new',list(new),'external',ext,'ambiguous',amb)
    if ext or amb: continue
    for nm,b in new.items():
        ks=list(re.finditer(r'\[\[package\]\]\nname = "([^"]+)"',t)); pos=next((m.start() for m in ks if m[1]>nm),None)
        t=t[:pos]+b+'\n\n'+t[pos:] if pos is not None else t.rstrip('\n')+'\n\n'+b+'\n'
    m=re.search(r'\[\[package\]\]\nname = "'+host+r'"\n.*?\n\]\n',t,re.S); h,b=m[0].split('dependencies = [\n')
    if f' "{n}",' not in b: t=t.replace(m[0],h+'dependencies = [\n'+''.join(sorted(b[:-2].splitlines(True)+[f' "{n}",\n']))+']\n',1)
    open(p,'w').write(t); print('   written')
