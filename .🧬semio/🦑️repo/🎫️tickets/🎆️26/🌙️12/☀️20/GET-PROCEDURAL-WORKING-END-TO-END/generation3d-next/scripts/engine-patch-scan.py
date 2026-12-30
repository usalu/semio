import re,os,glob,sys
G=sys.argv[1]
def lst(f,v):
    t=open(os.path.join(G,f)).read()
    m=re.search(v+r'="\n(.*?)\n"',t,re.S)
    return m[1].split() if m else []
for label,f,v in [('B','apply-b.sh','PATCHES_B'),('C','apply-c.sh','PATCHES_C'),('D','apply-d.sh','PATCHES_D')]:
    for e in lst(f,v):
        opt=e.endswith('?'); e=e.rstrip('?'); k,n=e.split(':')
        d={'3d':G,'2d':G+'/../generation2d-next','flow':G+'/../flow-extensions-next'}[k]
        p=f'{d}/{n}.patch'
        if not os.path.exists(p): print(label,e,'MISSING'); continue
        cur=None; res={}
        for l in open(p,errors='replace'):
            if l.startswith('+++ ') or l.startswith('--- '):
                q=l[4:].split('\t')[0].strip().strip('"')
                if q!='/dev/null': cur=q
                continue
            if cur and '📐️brep/⚙️engine' in cur and l[:1] in '+-':
                r=res.setdefault(cur.split('📐️brep/⚙️engine/')[1],[0,0]); r[l[0]=='-']+=1
        if res:
            print(label,e)
            for x,(a,r) in res.items(): print('     +%d -%d %s'%(a,r,x))
