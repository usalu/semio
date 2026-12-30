import sys
def psi_e(lam,d,ri=.13,re=.04,L=None,n=12):
    L=L or max(4*d,1.5); h=d/n; N=round((L+d)/h)
    # wall occupies x<d or y<d (exterior faces x=0,y=0), interior corner at (d,d); nodes = cell centres
    T=[[0.5]*N for _ in range(N)]
    wall=lambda i,j: i<n or j<n
    w=1.9
    gi=1/(h/2/lam+ri)*h; ge=1/(h/2/lam+re)*h
    cells=[(i,j) for i in range(N) for j in range(N) if wall(i,j)]
    st={}
    for i,j in cells:
        s=0;b=0;nb=[]
        for a,c in((i+1,j),(i-1,j),(i,j+1),(i,j-1)):
            if a<0 or c<0: s+=ge
            elif a>=N or c>=N: pass
            elif wall(a,c): s+=lam; nb.append((a,c))
            else: s+=gi; b+=gi
        st[i,j]=(s,b,nb)
    for it in range(6000):
        m=0
        for i,j in cells:
            s,b,nb=st[i,j]
            t=(b+lam*sum(T[a][c] for a,c in nb))/s
            dlt=w*(t-T[i][j]); T[i][j]+=dlt; m=max(m,abs(dlt))
        if m<1e-8: break
    q=sum(ge*((i==0)+(j==0))*T[i][j] for i,j in cells if i==0 or j==0)
    U=1/(ri+re+d/lam)
    return U,q-2*U*N*h
for lam,d in((.035,.14),(.8,.24),(.8,.365),(2.1,.2),(2.3,.6),(3.5,.8)):
    U,p=psi_e(lam,d); print(f'lam={lam} d={d} U={U:.2f} psi_e={p:.3f}')
