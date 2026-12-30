import math,random
def el(r,t,E,fy,p,Q):
    s=0.6*E*t/r; pr=p*r/t/s
    if not 0<=pr<5: return None
    d=0.06/Q*math.sqrt(r/t); red=1-1.24*d*(math.sqrt(1+2/(1.24*d))-1); a=red*s; l=fy/a
    s0=fy*(1-l/4) if l<=2 else a
    v=(1-pr/5)*(1-s0/s); return s*(0.19+0.81*math.sqrt(max(0,1-v*v)))
def pl(r,t,E,fy,p):
    h=p*r/t/fy
    if not 0<=h<=1: return None
    k=r/t/400; return 0.6*E*t/r*(1-h*h)*(1-1/(1.12+k**1.15))*((k+fy/250e6)/(k+1))
if __name__=='__main__':
    random.seed(1); bad={'el':0,'pl':0}; ex={}
    for n in range(4000):
        r=random.uniform(2,40);E=random.uniform(1.9e11,2.1e11);fy=random.uniform(2e8,4.6e8);p=random.choice([0,random.uniform(0,3e5)]);Q=random.choice([1,1.5,2.5])
        ts=[r/2000*(1.03**i) for i in range(220)]; ts=[t for t in ts if t<r]
        for k,f in(('el',lambda t:el(r,t,E,fy,p,Q)),('pl',lambda t:pl(r,t,E,fy,p))):
            v=[(t,f(t)) for t in ts]; v=[x for x in v if x[1] is not None]
            for a,b in zip(v,v[1:]):
                if b[1]<a[1]*(1-1e-9): bad[k]+=1; ex.setdefault(k,[]).append((round(r/a[0],1),round(b[1]/a[1],4))); break
    print(bad,{k:sorted(v)[:3]+sorted(v)[-3:] for k,v in ex.items()})
