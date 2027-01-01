import glob,json,os,sys,time,random
t=time.time();head={};names=0;lines=0;shas=set();bases=0
files=sorted(glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'))
for f in files:
    try:h=open(f,'rb')
    except OSError:continue
    with h:
        for l in h:
            try:e=json.loads(l);p=e['path'];c=e['hlc'];op=e['operation']
            except Exception:continue
            lines+=1
            if op=='put':s=e.get('sha256','');shas.add(bytes.fromhex(s)) if len(s)==64 else None
            old=head.get(p)
            if old is None or c>old[0]:
                head[p]=(c,0 if op=='put' else 1 if op=='delete' else 2,e.get('sha256') or e.get('target') or '',int(e.get('bytes') or 0))
    if time.time()-t>100:print('time limit, stopped at',f);break
n=[0,0,0]
for v in head.values():n[v[1]]+=1
print('segments',len(files),'events',lines,'distinct paths',len(head),'put/delete/link',n,'distinct sha',len(shas),'distinct hlc',len({v[0] for v in head.values()}))
print('mean path bytes',sum(len(p.encode()) for p in head)/max(1,len(head)),'seconds',time.time()-t)
N=int(sys.argv[2]);paths=list(head);random.seed(1)
if len(paths)>N:paths=random.sample(paths,N)
extra=0
rows={p:head[p] for p in paths};i=0
while len(rows)<N:
    p=paths[i%len(paths)];v=head[p];a=p.rsplit('/',1);q=(a[0]+'/' if len(a)>1 else '')+'~%d'%(i//len(paths))+a[-1]
    rows[q]=v;i+=1;extra+=1
print('padded rows',extra)
with open(sys.argv[1],'wb') as o:
    for p,v in sorted(((p.encode(),v) for p,v in rows.items())):
        c,op,s,b=v;s=s.encode();c=c.encode()
        o.write(b'%c%c'%(op,len(c))+len(p).to_bytes(2,'little')+len(s).to_bytes(2,'little')+p+c+s)
