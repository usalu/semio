src=open(__file__.replace('-lists','')).read().split('# imports')[0].split('crates=0;')[0]
exec(src)
import statistics
H=sum(map(row,HS)); n=0; g=0; lists=0; chunks=0; once={}
import hashlib
rows=[]
for c in [f for f in have if f.endswith('Cargo.toml')]:
    try: m=tomllib.load(open(c,'rb'))
    except Exception: continue
    if 'package' not in m: continue
    d=os.path.dirname(c)
    e=[m.get('lib',{}).get('path','src/lib.rs'),'src/main.rs','build.rs']+[b['path'] for b in m.get('bin',[]) if 'path' in b]
    te=[b['path'] for k in('test','example','bench') for b in m.get(k,[]) if 'path' in b]
    p=walk([norm(os.path.join(d,x)) for x in e],False); q=walk([norm(os.path.join(d,x)) for x in e+te],True); n+=1
    a,b=sum(map(row,p)),sum(map(row,q)); rows.append((a,b)); lists+=3*a+2*b; g+=5*H
    for s in (p,q):
        k=frozenset(s); once[k]=sum(map(row,k))
print('crates',n,'helper bytes per group',H,'helpers MB',g/1e6,'own lists MB',lists/1e6,'each list once MB',(sum(once.values())+H)/1e6)
print('median own list',statistics.median(a for a,_ in rows),statistics.median(b for _,b in rows))
low=0
merged=0
for a,b in rows:
    same=a==b; merged+=same
    low+= (4 if same else 5)*H + (2*a+2*b if same else 3*a+2*b)
print('crates without test files in the list',merged,'low MB',low/1e6)
print('q once per crate MB',sum(b+H for _,b in rows)/1e6)
