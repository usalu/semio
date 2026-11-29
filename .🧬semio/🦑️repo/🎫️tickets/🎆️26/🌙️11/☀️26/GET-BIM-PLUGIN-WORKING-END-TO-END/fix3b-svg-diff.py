import re,sys,collections
def load(p):
    s=open(p,encoding='utf8').read()
    views=re.split(r'(?=<g\s+id="view-)',s)[1:]
    out={}
    for v in views:
        name=re.match(r'<g\s+id="view-([^"]+)"',v).group(1)
        segs=[]
        for m in re.finditer(r'<path\s+d="([^"]+)"\s+class="([^"]*)"(?:[^>]*?data-element="([^"]*)")?',v):
            d,c,e=m.groups()
            nums=[float(x) for x in re.findall(r'-?\d+\.?\d*',d)]
            for sub in re.split(r'(?=M)',d):
                nums=[float(x) for x in re.findall(r'-?\d+\.?\d*',sub)]
                pts=list(zip(nums[0::2],nums[1::2]))
                if not pts: continue
                closed=sub.strip().endswith('Z')
                for a,b in zip(pts,pts[1:]+([pts[0]] if closed else [])):
                    segs.append((a,b,c,e))
        out[name]=segs
    return out
old=load(sys.argv[1]);new=load(sys.argv[2])
def cov(segs):
    return segs
def on_seg(p,a,b,t=0.02):
    ax,ay=a;bx,by=b;px,py=p
    dx,dy=bx-ax,by-ay;l=dx*dx+dy*dy
    if l==0: return abs(px-ax)<t and abs(py-ay)<t
    u=((px-ax)*dx+(py-ay)*dy)/l
    if u<-t or u>1+t: return False
    return abs(px-(ax+u*dx))<t and abs(py-(ay+u*dy))<t
def covered(seg,segs):
    a,b=seg
    n=20
    for i in range(n+1):
        p=(a[0]+(b[0]-a[0])*i/n,a[1]+(b[1]-a[1])*i/n)
        if not any(on_seg(p,x,y) for x,y,_,_ in segs): return False
    return True
for v in old:
    ns=new.get(v,[])
    miss=collections.Counter();tot=0;zl_o=sum(1 for a,b,_,_ in old[v] if a==b);zl_n=sum(1 for a,b,_,_ in ns if a==b)
    for a,b,c,e in old[v]:
        if a==b or 'region' in c: continue
        if not covered((a,b),ns):
            L=((a[0]-b[0])**2+(a[1]-b[1])**2)**.5
            miss[(c,e)]+=1; tot+=L
            print(v,'MISSING',a,b,c,e,round(L,2))
    print('##',v,'old',len(old[v]),'new',len(ns),'missing len',round(tot,1),'zl old/new',zl_o,zl_n)
