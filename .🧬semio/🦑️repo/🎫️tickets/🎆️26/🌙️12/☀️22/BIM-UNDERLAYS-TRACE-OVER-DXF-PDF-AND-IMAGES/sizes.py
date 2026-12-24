"""📏️ Bytes in the file against bytes stored, per kind of geometry, in the underlay chunk encoding."""
import random,zlib,math
random.seed(3)
def vz(n):
    n=(n<<1)^(n>>63); o=bytearray()
    while n>127: o.append(n&127|128); n>>=7
    o.append(n); return bytes(o)
def vu(n):
    o=bytearray()
    while n>127: o.append(n&127|128); n>>=7
    o.append(n); return bytes(o)
def enc(paths,step):
    o=bytearray(); px=py=0
    for closed,pts in paths:
        o+=vu(len(pts)<<1|closed)
        for x,y in pts:
            a,b=round(x/step),round(y/step); o+=vz(a-px)+vz(b-py); px,py=a,b
    return bytes(o)
W,H=60000.0,40000.0  # mm sheet model
def line(): 
    x,y=random.uniform(0,W),random.uniform(0,H); l=random.choice([100,240,500,1200,3000]); d=random.choice([(1,0),(0,1),(.7071,.7071)]); return (0,[(x,y),(x+l*d[0],y+l*d[1])])
def poly(n,s):
    x,y=random.uniform(0,W),random.uniform(0,H); a=random.random()*6; p=[]
    for _ in range(n): p.append((x,y)); a+=random.uniform(-.5,.5); x+=s*math.cos(a); y+=s*math.sin(a)
    return (0,p)
def dl(p):
    (x,y),(u,v)=p[1]; h='%X'%random.randrange(1<<20)
    return f"  0\r\nLINE\r\n  5\r\n{h}\r\n330\r\n1F\r\n100\r\nAcDbEntity\r\n  8\r\nA-WALL-FULL\r\n100\r\nAcDbLine\r\n 10\r\n{x:.12g}\r\n 20\r\n{y:.12g}\r\n 30\r\n0.0\r\n 11\r\n{u:.12g}\r\n 21\r\n{v:.12g}\r\n 31\r\n0.0\r\n"
def dp(p):
    h='%X'%random.randrange(1<<20)
    return f"  0\r\nLWPOLYLINE\r\n  5\r\n{h}\r\n330\r\n1F\r\n100\r\nAcDbEntity\r\n  8\r\nA-FURN\r\n100\r\nAcDbPolyline\r\n 90\r\n{len(p[1])}\r\n 70\r\n0\r\n 43\r\n0.0\r\n"+''.join(f" 10\r\n{x:.12g}\r\n 20\r\n{y:.12g}\r\n" for x,y in p[1])
def pdfl(p): return ''.join(f"{x/35.28:.2f} {y/35.28:.2f} {'l' if i else 'm'}\n" for i,(x,y) in enumerate(p[1]))+"S\n"
def rep(name,paths,text,comp=False):
    raw=text.encode(); size=len(zlib.compress(raw,6)) if comp else len(raw); seg=sum(len(p[1])-1 for p in paths)
    r=[]
    for k in (7,6):
        step=10.0**(math.floor(math.log10(W/10**k))) if not comp else 10.0**(math.floor(math.log10(W/35.28/10**k)))
        q=paths if not comp else [(c,[(x/35.28,y/35.28) for x,y in pts]) for c,pts in paths]
        e=enc(q,step); z=zlib.compress(e,6); r+= [len(e)/size,len(z)/size]
    tgt=20 if comp else 30
    print(f"{name:28s} file B/segment {size/seg:6.1f} | {tgt} MB file = {tgt*1e6/(size/seg)/1e3:7.0f}k segments | stored MB raw/deflated: step 1e-7 {tgt*r[0]:.2f}/{tgt*r[1]:.2f}  step 1e-6 {tgt*r[2]:.2f}/{tgt*r[3]:.2f}")
L=[line() for _ in range(20000)]; P=[poly(12,120) for _ in range(4000)]; C=[poly(200,15) for _ in range(300)]
for n,q,d in (("LINE",L,dl),("polyline, 12 points",P,dp),("dense curve, 200 points",C,dp)): rep("DXF "+n,q,''.join(map(d,q)))
for n,q in (("lines",L),("polyline, 12 points",P),("dense curve, 200 points",C)): rep("PDF "+n,q,''.join(map(pdfl,q)),True)
print('--- PDF at 0.01 pt (the precision written), deflated, and as base64 text')
for n,q in (("lines",L),("polyline, 12 points",P),("dense curve, 200 points",C)):
    raw=''.join(map(pdfl,q)).encode(); f=len(zlib.compress(raw,6)); z=len(zlib.compress(enc([(c,[(x/35.28,y/35.28) for x,y in pts]) for c,pts in q],.01),6))
    print(f"{n:26s} 20 MB -> {20*z/f:.1f} MB, text {20*z/f*4/3:.1f} MB; 8 MiB of text = {8.39*.75/(z/f):.0f} MB PDF")
print('--- DXF, share of block inserts: one INSERT record'); ins="  0\r\nINSERT\r\n  5\r\n3A2F1\r\n330\r\n1F\r\n100\r\nAcDbEntity\r\n  8\r\nA-DOOR\r\n100\r\nAcDbBlockReference\r\n  2\r\nDOOR-90\r\n 10\r\n12345.6789\r\n 20\r\n2345.6789\r\n 30\r\n0.0\r\n 50\r\n90.0\r\n"; print(len(ins),'B in the file against about 50 B raw stored')
