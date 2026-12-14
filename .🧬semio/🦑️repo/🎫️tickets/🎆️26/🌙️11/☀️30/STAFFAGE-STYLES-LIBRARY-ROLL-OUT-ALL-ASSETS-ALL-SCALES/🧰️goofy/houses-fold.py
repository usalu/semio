import json,glob,math,sys
def qrot(q,v):
    x,y,z,w=q; ux,uy,uz=v
    # v + 2*cross(q.xyz, cross(q.xyz,v)+w*v)
    cx=y*uz-z*uy+w*ux; cy=z*ux-x*uz+w*uy; cz=x*uy-y*ux+w*uz
    return (ux+2*(y*cz-z*cy),uy+2*(z*cx-x*cz),uz+2*(x*cy-y*cx))
def sp(x,e): return math.copysign(abs(x)**e,x)
def fault(S):
    n=len(S)
    T=[]
    for i in range(n):
        d=[S[min(n-1,i+1)]["at"][j]-S[max(0,i-1)]["at"][j] for j in range(3)]
        l=math.sqrt(sum(c*c for c in d)); T.append([c/l for c in d] if l>1e-12 else [0,0,1])
    F=[(qrot(s["rotation"],(1,0,0)),qrot(s["rotation"],(0,1,0)),qrot(s["rotation"],(0,0,1))) for s in S]
    N=[tuple((-1 if sum(f[2][j]*T[i][j] for j in range(3))<0 else 1)*c for c in f[2]) for i,f in enumerate(F)]
    R=[]
    for s,f in zip(S,F):
        e=2/s.get("exponent",2)
        R.append([tuple(s["at"][j]+f[0][j]*s["rx"]*sp(math.cos(2*math.pi*k/32),e)+f[1][j]*s["ry"]*sp(math.sin(2*math.pi*k/32),e) for j in range(3)) for k in range(32)])
    for i in range(n-1):
        a,b=S[i]["at"],S[i+1]["at"]
        if any(sum((p[j]-b[j])*N[i+1][j] for j in range(3))>=-1e-9 for p in R[i]) or any(sum((p[j]-a[j])*N[i][j] for j in range(3))<=1e-9 for p in R[i+1]): return (i,i+1)
    return None
tot=0
for p in sorted(glob.glob("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/*/🎭️styles/goofy/🔣️.json")):
    r=json.load(open(p)); r=r.get("rendition",r); bad=[]
    for sc,v in r["volumes"].items():
        for s in v["body"]:
            if s.get("kind")=="loft":
                S=s["sections"]
                if any(x["rx"]<=1e-4 or x["ry"]<=1e-4 for x in S): bad.append((sc,s["id"],"zero"))
                elif any(sum((x-y)**2 for x,y in zip(a["at"],b["at"]))<1e-18 for a,b in zip(S,S[1:])): bad.append((sc,s["id"],"same"))
                elif fault(S): bad.append((sc,s["id"],fault(S)))
    tot+=len(bad); print(p.split("/")[-4],len(bad),bad[:12])
sys.exit(1 if tot else 0)
