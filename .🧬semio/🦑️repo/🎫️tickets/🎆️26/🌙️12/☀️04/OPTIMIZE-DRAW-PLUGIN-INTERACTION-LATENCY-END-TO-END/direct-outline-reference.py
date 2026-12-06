import json,glob,math,sys
FIXTURE=glob.glob("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🖊️stroke/🔣️.json")[0]
def ellipse_perimeter(a,b,n=200000):
    return sum(math.hypot(a*math.sin(2*math.pi*k/n),b*math.cos(2*math.pi*k/n)) for k in range(n))*2*math.pi/n
def capsule_interval(a,b,r,x):
    spans=[]
    for c in(a,b):
        d=r*r-(x-c[0])**2
        if d>=0:s=math.sqrt(d);spans.append((c[1]-s,c[1]+s))
    ex,ey=b[0]-a[0],b[1]-a[1];length=math.hypot(ex,ey)
    if length>0:
        tx,ty=ex/length,ey/length;nx,ny=-ty,tx
        corners=[(a[0]+nx*r,a[1]+ny*r),(b[0]+nx*r,b[1]+ny*r),(b[0]-nx*r,b[1]-ny*r),(a[0]-nx*r,a[1]-ny*r)]
        ys=[]
        for i in range(4):
            p,q=corners[i],corners[(i+1)%4]
            if (p[0]-x)*(q[0]-x)<=0 and p[0]!=q[0]:ys.append(p[1]+(q[1]-p[1])*(x-p[0])/(q[0]-p[0]))
            elif p[0]==q[0]==x:ys+= [p[1],q[1]]
        if ys:spans.append((min(ys),max(ys)))
    return (min(s[0] for s in spans),max(s[1] for s in spans)) if spans else None
def capsule_union_area(segments,r,n=200000):
    lo=min(min(a[0],b[0]) for a,b in segments)-r;hi=max(max(a[0],b[0]) for a,b in segments)+r;h=(hi-lo)/n;total=0.0
    for k in range(n):
        x=lo+(k+0.5)*h;spans=sorted(filter(None,(capsule_interval(a,b,r,x) for a,b in segments)));length=0.0;current=None
        for s in spans:
            if current is None:current=list(s)
            elif s[0]<=current[1]:current[1]=max(current[1],s[1])
            else:length+=current[1]-current[0];current=list(s)
        if current:length+=current[1]-current[0]
        total+=length*h
    return total
def query(width,cap,join,dash,flatness=0.0002):
    return {"transform":[1,0,0,1,0,0],"tolerance":0,"flatness":flatness,"fill":False,"fillRule":"nonzero","stroke":{"width":width,"cap":cap,"join":join,"dash":dash}}
def poly(points,closed):
    segments=[{"kind":"move","to":points[0]}]+[{"kind":"line","to":p} for p in points[1:]]
    return segments+([{"kind":"close"}] if closed else [])
cases=[]
a,b,r=6.0,1.5,2.0
tight=[[50+a*math.cos(2*math.pi*k/64),50+b*math.sin(2*math.pi*k/64)] for k in range(64)]
tight_area=0.5*sum(tight[k][0]*tight[(k+1)%64][1]-tight[(k+1)%64][0]*tight[k][1] for k in range(64))
tight_perimeter=sum(math.hypot(tight[(k+1)%64][0]-tight[k][0],tight[(k+1)%64][1]-tight[k][1]) for k in range(64))
cases.append({"name":"ellipse64-thick-tight-round","segments":poly(tight,True),"query":query(4,"butt","round",[]),"expected":{"area":tight_area+tight_perimeter*r+math.pi*r*r,"relativeTolerance":0.0002,"reference":"Steiner formula A+P*r+pi*r^2 of the convex 64-gon sampled on a tight ellipse, inner side fully covered (r > inradius)"}})
n=24;ring=[[50+math.cos(2*math.pi*k/n),50+math.sin(2*math.pi*k/n)] for k in range(n)]
side=2*math.sin(math.pi/n);area=0.5*n*math.sin(2*math.pi/n);perimeter=n*side;r=2.0
cases.append({"name":"polygon24-short-segments-round","segments":poly(ring,True),"query":query(4,"butt","round",[]),"expected":{"area":area+perimeter*r+math.pi*r*r,"relativeTolerance":0.0002,"reference":"Steiner formula A+P*r+pi*r^2 of the convex polygon, inner side fully covered (r > inradius)"}})
cases.append({"name":"polygon24-short-segments-miter","segments":poly(ring,True),"query":query(4,"butt","miter",[]),"expected":{"area":area+perimeter*r+n*r*r*math.tan(math.pi/n),"relativeTolerance":0.0002,"reference":"A+P*r+n*r^2*tan(pi/n) of the convex polygon with miter joins, inner side fully covered"}})
def capsule_case(name,points,width,cap_round_dashes=None,dash=None):
    r=width/2
    if dash is None:segments=list(zip(points,points[1:]))
    else:
        segments=cap_round_dashes
    return name,segments,r
hairpin=[[10,10],[90,10],[10,12]]
name,seg,r=capsule_case("hairpin-round-round",hairpin,8)
cases.append({"name":name,"segments":poly(hairpin,False),"query":query(8,"round","round",[]),"expected":{"area":capsule_union_area(seg,r),"relativeTolerance":0.0002,"reference":"capsule union by exact per-column interval merge (python, 200000 columns)"}})
zig=[[10+k,10+(k%2)*2] for k in range(12)]
name,seg,r=capsule_case("zigzag-short-round",zig,4)
cases.append({"name":name,"segments":poly(zig,False),"query":query(4,"round","round",[]),"expected":{"area":capsule_union_area(seg,r),"relativeTolerance":0.0002,"reference":"capsule union by exact per-column interval merge (python, 200000 columns)"}})
spike=[[20,50],[80,45],[20,40]]
name,seg,r=capsule_case("spike-thick-round",spike,12)
cases.append({"name":name,"segments":poly(spike,False),"query":query(12,"round","round",[]),"expected":{"area":capsule_union_area(seg,r),"relativeTolerance":0.0002,"reference":"capsule union by exact per-column interval merge (python, 200000 columns)"}})
dashes=[((10+4*k,10),(11+4*k,10)) for k in range(20)]
cases.append({"name":"dashed-round-short","segments":poly([[10,10],[88.5,10]],False),"query":query(4,"round","miter",[1,3]),"expected":{"area":capsule_union_area(dashes,2.0),"relativeTolerance":0.0002,"reference":"capsule union by exact per-column interval merge (python, 200000 columns)"}})
data=json.load(open(FIXTURE,encoding="utf-8"))
names={c["name"] for c in cases}|{"ellipse-thick-tight-round"}
data=[c for c in data if c["name"] not in names]+cases
open(FIXTURE,"w",encoding="utf-8").write(json.dumps(data,indent=2,ensure_ascii=False)+"\n")
for c in cases:print(c["name"],c["expected"]["area"])
