"""🔥️ Protected steel of EN 1993-1-2, 4.2.5.2 against implicit one-dimensional heat conduction through the protection: how far the formula is too cold, for each phi at 20 degrees C, with phi at the steel temperature and with phi at 20 degrees C."""
import numpy as np, itertools
g=lambda t: 20+345*np.log10(8*t/60+1)
def ca(T):
    if T<20: T=20
    if T<600: return 425+.773*T-1.69e-3*T*T+2.22e-6*T**3
    if T<735: return 666+13002/(738-T)
    if T<900: return 545+17820/(T-731)
    return 650.
def run(t_end,A,d,l,c,r,dt=5.,mode="limit",const=False):
    """mode raw: plain formula; limit: 4.2.5.2 no fall while gas heats; hist returned as max drop & final"""
    T=20.;n=int(round(t_end/dt));lo=20.;drop=0;osc=False
    for i in range(1,n+1):
        g1,g0=g(i*dt),g((i-1)*dt); C=ca(T); phi=c*r/((ca(20.) if const else C)*7850)*d*A
        dT=l/d*A/(C*7850)*((g0)-T)/(1+phi/3)*dt-(np.exp(min(phi/10,700))-1)*(g1-g0)
        if mode!="raw" and g1>g0: dT=max(dT,0)
        T+=dT
        if T>g1+1e-9: osc=True
        lo=min(lo,T)
        if not np.isfinite(T) or abs(T)>1e6: return T,lo,True
    return T,lo,osc
def pde(t_end,A,d,l,c,r,n=60,dt=1.):
    """1D conduction through the board (surface = gas, back face = steel lump); implicit, specific heat of steel temperature dependent"""
    h=d/n;T=np.full(n+1,20.);L=l/h
    for i in range(1,int(t_end/dt)+1):
        M=np.zeros((3,n+1)); b=np.zeros(n+1)
        from scipy.linalg import solve_banded
        cap=np.full(n+1,c*r*h);cap[n]=c*r*h/2+ca(T[n])*7850/A
        M[1,0]=1;b[0]=g(i*dt)
        for k in range(1,n+1):
            east=L if k<n else 0
            M[1,k]=cap[k]/dt+L+east;M[2,k-1]=-L
            if k<n:M[0,k+1]=-L
            b[k]=cap[k]/dt*T[k]
        T=solve_banded((1,1),M,b)
    return T[n]
import collections
B=collections.defaultdict(list)
for (l,c,r) in ((.12,1000.,800.),(.2,1700.,800.),(1.,1000.,2300.),(.12,1000.,300.),(.1,1000.,150.),(.05,1000.,1000.)):
  for A in (60,150,300,450):
    for phi in (.5,1,1.5,2,2.5,3,3.5,4,5,6,8,12):
      d=phi/(c*r/(440*7850)*A)
      if not .004<d<.2: continue
      for t in (1800,3600,5400,7200,10800):
        a=run(t,A,d,l,c,r,1.)[0]; k=run(t,A,d,l,c,r,1.,"limit",True)[0]; p=pde(t,A,d,l,c,r,40,10.)
        B[phi].append((p-a,p-k,"l%g c%g r%g A%g d%.3f t%d a%.0f pde%.0f"%(l,c,r,A,d,t/60,a,p)))
for phi,v in sorted(B.items()):
    w=max(v); print(phi,"n",len(v),"worst shortfall varying phi %.1f"%w[0],w[2],"| phi at 20C: %.1f"%max(x[1] for x in v))
