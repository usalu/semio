import math,random
ps=lambda t:610.5*math.exp(17.269*t/(237.3+t)) if t>=0 else 610.5*math.exp(21.875*t/(265.5+t))
d0=2e-10;S=7776000
def bal(layers,sub=1,ps_dry=1700):
    # layers (d,lam,mu); returns mass, capacity ; hull method
    L=[]
    n=len(layers)
    for i,(d,l,m) in enumerate(layers):
        sd=d*m
        if i==n-1: sd=max(sd,.1)
        for k in range(sub): L.append((d/l/sub,sd/sub))
    R=.25+.04+sum(r for r,_ in L)
    T=[20-25*.25/R]; x=[0]; rc=.25
    for r,s in L: rc+=r; T.append(20-25*rc/R); x.append(x[-1]+s)
    P=[ps(t) for t in T]; pi,pe=1168.,321.
    N=len(x); nodes=[(0,pi)]+[(x[k],P[k]) for k in range(1,N-1)]+[(x[-1],pe)]
    # lower convex hull of (x, psat) with fixed ends -> taut string
    h=[]
    for p in nodes:
        while len(h)>=2 and (h[-1][1]-h[-2][1])*(p[0]-h[-1][0])>=(p[1]-h[-1][1])*(h[-1][0]-h[-2][0]): h.pop()
        h.append(p)
    m=0
    for a,b,c in zip(h,h[1:],h[2:]): m+=max(0,d0*((a[1]-b[1])/(b[0]-a[0])-(b[1]-c[1])/(c[0]-b[0]))*S)
    if len(h)>2:
        f=d0*(ps_dry-1200)*S
        cap=f/h[1][0]+f/(x[-1]-h[-2][0])
    else: cap=None
    return m,cap
random.seed(1)
mats=[('plaster',(.01,.02),.7,10),('gyps',(.0125,.0126),.25,8),('brick',(.115,.365),.6,8),('conc',(.1,.25),2.1,100),('aac',(.1,.365),.12,5),('wool',(.04,.24),.035,1),('eps',(.04,.2),.035,40),('woodf',(.02,.16),.045,3),('osb',(.012,.022),.13,200),('soft',(.02,.06),.13,50),('render',(.008,.02),.8,20),('foil',(.0002,.00021),.3,10000),('cork',(.02,.1),.05,10),('cal',(.03,.1),.06,4)]
flip=[];worst=[];bad=0;N=60000
for _ in range(N):
    st=[random.choice(mats) for _ in range(random.randint(1,5))]
    la=[(random.uniform(*m[1]),m[2],m[3]) for m in st]
    if sum(d/l for d,l,_ in la)<1.2 or len(la)<2: continue
    cnt=globals().get('cnt',0)+1
    a=bal(la);b=bal(la,20)
    if b[1] and b[0]>1e-3 and b[1]<b[0] and not(a[1] and a[0]>0 and a[1]<a[0]): flip.append((round(a[0],3),a[1],round(b[0],3),round(b[1],3),[m[0]+f' {l[0]:.3f}' for m,l in zip(st,la)]))
    if b[0]-a[0]>0.02: worst.append((round(b[0]-a[0],3),round(a[0],3),round(b[0],3),[m[0]+f' {l[0]:.3f}' for m,l in zip(st,la)]))
    if a[0]==0 and b[0]>1e-3: bad+=1
worst.sort(reverse=True); print(len(worst),bad)
for w in worst[:6]: print(w)
z=[w for w in worst if w[1]==0]; print('zero->mass',z[:6])
lim=[w for w in worst if w[1]<=1<w[2] or w[1]<=.5<w[2]]; print('across limit',len(lim),lim[:6])

print(cnt,'dry flip',len(flip));print(*sorted(flip,key=lambda f:-f[2])[:8],sep='\n')
print(*[w for w in worst if w[1]==0][:3],sep='\n')