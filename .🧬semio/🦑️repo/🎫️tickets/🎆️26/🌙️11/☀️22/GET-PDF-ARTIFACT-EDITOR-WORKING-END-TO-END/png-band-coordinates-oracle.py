import json,pathlib
from fractions import Fraction as F
p=pathlib.Path(__file__).parent
cases=json.loads((p/'png-band-coordinates.json').read_text());result=[]
def f(x):return F(str(x))
def frac(x):return [x.numerator,x.denominator]
for c in cases:
 left,top,fw,fh=map(f,c['frame']);width,height=c['size'];start,count=c['band'];x,y=c['pixel'];dx,dy=map(f,c['sample']);assert 0<=start<height and 0<count<=height-start and 0<=y<count and 0<=x<width
 a,b,cc,d,e,g=map(f,c['matrix']);det=a*d-b*cc;assert det!=0
 gx=F(x)+dx;gy=F(start+y)+dy;wx=left+gx*fw/width;wy=top+gy*fh/height;u=(d*(wx-e)-cc*(wy-g))/det;v=(-b*(wx-e)+a*(wy-g))/det
 l,t,r,bot=map(f,c['clip']);result.append({'name':c['name'],'global':[frac(gx),frac(gy)],'world':[frac(wx),frac(wy)],'source':[frac(u),frac(v)],'inside':l<=gx<r and t<=gy<bot})
out=p/'🗑️generated';out.mkdir(exist_ok=True);(out/'png-band-coordinate-oracle.json').write_text(json.dumps(result));print('Rational coordinate oracle: %d cases'%len(result))
