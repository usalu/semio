import re,glob,os,json
import shapely
from shapely.geometry import Polygon,LineString
def rings(d):
    out=[]
    for sub in re.split('(?=M)',d):
        if not sub: continue
        assert set(re.findall('[A-Za-z]',sub))<=set('MLZ'),sub
        n=[float(v) for v in re.findall(r'-?\d*\.?\d+',sub)]
        out.append((list(zip(n[::2],n[1::2])),sub.endswith('Z')))
    return out
def geo(r): return shapely.unary_union([shapely.boundary(Polygon(p)) if c and len(p)>2 else LineString(p) for p,c in r])
def parity(r):
    g=Polygon()
    for p,c in r:
        if len(p)>2: g=g.symmetric_difference(shapely.make_valid(Polygon(p)))
    return g
for c in ['walker-line','walker-thermal']:
    files=sorted(os.listdir(f'out-cur/{c}')); differ=0; h=a=0.0; rest=0
    for f in files:
        x=open(f'out-oldunion/{c}/{f}').read(); y=open(f'out-cur/{c}/{f}').read()
        if not f.endswith('.svg'):
            print(c,f,'equal' if x==y else ('differs', re.sub('sha256:[0-9a-f]+','',x)==re.sub('sha256:[0-9a-f]+','',y))); continue
        strip=lambda s:re.sub(r' d="[^"]*"',' d=""',re.sub(r'sha256:[0-9a-f]{64}','',s))
        if strip(x)!=strip(y): rest+=1
        for p,q in zip(re.findall(r' d="([^"]*)"',x),re.findall(r' d="([^"]*)"',y)):
            if p!=q:
                differ+=1
                h=max(h,shapely.hausdorff_distance(geo(rings(p)),geo(rings(q)),densify=0.01)); a=max(a,parity(rings(p)).symmetric_difference(parity(rings(q))).area)
    print(c,len(files),'paths differing',differ,'other text differing',rest,'max hausdorff mm',h,'max area diff mm2',a, shapely.__version__)
