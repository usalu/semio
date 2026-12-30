"""Stepwise formula of protected aluminium against implicit 1-D conduction through the board, sorted by phi at 20 C."""
import math, itertools, numpy as np
from scipy.linalg import solve_banded
gas=lambda t:20+345*math.log10(8*t/60+1)
RHO=2700.
def formula(av,d,l,c,r,T,dt=5.):
    th=20.;t=0.;out={}
    while t<T-1e-9:
        g0,g1=gas(t),gas(t+dt);ca=.41*th+903;phi=c*r/(ca*RHO)*d*av
        th+=max(0.,l/d*av/(ca*RHO)*(g1-th)/(1+phi/3)*dt-(math.exp(phi/10)-1)*(g1-g0));t+=dt
        out[round(t)]=th
    return out
def conduction(av,d,l,c,r,T,dt=5.,n=40):
    dx=d/n;u=np.full(n+1,20.);t=0.;out={}
    while t<T-1e-9:
        t+=dt;g=gas(t);ca=.41*u[-1]+903
        a=np.zeros((3,n+1));b=u.copy();k=l*dt/(c*r*dx*dx)
        a[1,1:-1]=1+2*k;a[0,2:]=-k;a[2,:-2]=-k
        a[1,0]=1;a[0,1]=0;b[0]=g
        m=c*r*dx/2+ca*RHO/av;k2=l*dt/(dx*m);a[1,-1]=1+k2;a[2,-2]=-k2
        u=solve_banded((1,1),a,b);out[round(t)]=u[-1]
    return out
worst={}
for av,d,(l,c,r) in itertools.product((100,150,200,250,300,400),(.01,.02,.03,.04,.05,.06,.08,.1),((.12,1000,300),(.15,1200,450),(.2,1700,800),(.2,1200,600),(.12,1700,800),(.18,1000,900))):
    phi=c*r/(911.2*RHO)*d*av
    if phi>13: continue
    f,q=formula(av,d,l,c,r,7200),conduction(av,d,l,c,r,7200)
    for t in (1800,3600,5400,7200):
        if 60<q[t]<550:
            e=q[t]-f[t];b=math.ceil(phi*2)/2
            if b not in worst or e>worst[b][0]: worst[b]=(e,round(phi,2),av,d,l,c,r,t//60,round(f[t]),round(q[t]))
for b in sorted(worst): print(b,[round(x,3) if isinstance(x,float) else x for x in worst[b]])
