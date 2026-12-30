import struct,array,sys,collections
f=open(sys.argv[1],'rb'); h=f.read(96)
nparts=struct.unpack_from('<I',h,28)[0]
print('gen paths files queue',struct.unpack_from('<IIII',h,12))
d=f.read(nparts*64 if False else 0)
# directory entry size: probe
rest=f.read(nparts*128)
for es in (32,40,48,64,72,80,96,128):
    nb=es-8
    try:
        ents=[(rest[i*es:i*es+nb].split(b'\0')[0].decode('ascii'),struct.unpack_from('<Q',rest,i*es+nb)[0]) for i in range(nparts)]
    except Exception: continue
    import os
    if sum(l for _,l in ents)+nparts*es==struct.unpack_from('<Q',h,32)[0]: break
off=96+nparts*es; parts={}
for n,l in ents: parts[n]=(off,l); off+=l
for n,l in ents: print(n,l)
def get(n):
    o,l=parts[n]; f.seek(o); return f.read(l)
L=array.array('H',get('book.lengths')); fl=get('files.flags')
print('mean path',sum(L)/len(L),'sum',sum(L))
c=collections.Counter()
for i,x in enumerate(fl):
    live=x&1; op=(x>>1)&3
    c[(live,op)]+=1
print('flags (live,op 1put 2del 3link)',c)
# path bytes by state
pl=collections.Counter()
for i,x in enumerate(fl):
    pl[(x>>1)&3 if x&1 else 0]+=L[i]
print(pl)
starts=array.array('d',get('book.starts')); pages=get('book.pages')
pre=collections.Counter(); PL=collections.Counter()
for i,s in enumerate(starts):
    s=int(s); p=pages[s:s+L[i]]
    k=p.split(b'/')[0] if (p.startswith(b'.git') or p.startswith(b'.cache')) else b'tree'
    if p.startswith(b'.cache/'): k=b'/'.join(p.split(b'/')[:3])
    if p.startswith(b'.git/'): k=b'/'.join(p.split(b'/')[:2])
    pre[(k,(fl[i]>>1)&3)]+=1
for k,v in pre.most_common(16): print(k,v)
print('---')
r=lambda n:max(16,(n+15)//16*16)
mv=memoryview(pages)
T=collections.Counter(); dirs=set(); livedirs=set(); notgit=0
for i,s in enumerate(starts):
    s=int(s); n=L[i]; op=(fl[i]>>1)&3; p=pages[s:s+n]
    T['rows']+=1; T['path_all']+=r(n); T['op%d'%op]+=1; T['path_op%d'%op]+=r(n)
    proof= op!=2 and not p.startswith(b'.git/') and not p.startswith(b'.cache/f/index')
    if proof: T['proof']+=1; T['path_proof']+=r(n)
    if op!=2 and n>=0 and not p.startswith(b'.git/objects/'): T['live_noobj']+=1
    j=p.rfind(b'/')
    while j>0:
        d=p[:j]
        if d in dirs: break
        dirs.add(d); j=d.rfind(b'/')
print(dict(T))
print('dirs',len(dirs),'dirbytes',sum(r(len(d)) for d in dirs))
o,l=parts['memo:recent.hashes']; f.seek(o); j=__import__('json').loads(f.read(l)); rows=j['paths']
print('rings',len(rows),'shas',sum(len(x[2]) for x in rows),'maxdepth',max(len(x[2]) for x in rows))
print('===')
ld=set()
for i,s in enumerate(starts):
    if (fl[i]>>1)&3==2: continue
    s=int(s); d=pages[s:s+L[i]]
    j=d.rfind(b'/')
    while j>0:
        d=d[:j]
        if d in ld: break
        ld.add(d); j=d.rfind(b'/')
print('livedirs',len(ld),sum(r(len(d)) for d in ld))
