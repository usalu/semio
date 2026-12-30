"""🖼️ Verify held-drag visual change within the target page."""
import hashlib,json,pathlib,sys,pymupdf
before,after=map(pathlib.Path,sys.argv[1:3]);g=json.loads(sys.argv[3]);a=pymupdf.Pixmap(before.read_bytes());b=pymupdf.Pixmap(after.read_bytes());assert (a.width,a.height,a.n)==(b.width,b.height,b.n) and a.n in (3,4)
p=g['paper'];c=g['canvas'];assert p['zoom']>0 and c['width']>0 and c['height']>0
x0=(p['left']+95*p['zoom']-c['x'])*a.width/c['width'];y0=(p['top']+75*p['zoom']-c['y'])*a.height/c['height'];x1=(p['left']+260*p['zoom']-c['x'])*a.width/c['width'];y1=(p['top']+125*p['zoom']-c['y'])*a.height/c['height']
assert 0<=x0<x1<=a.width and 0<=y0<y1<=a.height
count=0
for y in range(int(y0),int(y1)):
 for x in range(int(x0),int(x1)):
  i=(y*a.width+x)*a.n
  if max(abs(a.samples[i+j]-b.samples[i+j]) for j in range(3))>=30:count+=1
assert count>=15,count
print(json.dumps({'changedPixels':count,'region':[x0,y0,x1,y1],'dimensions':[a.width,a.height],'beforeSha256':hashlib.sha256(before.read_bytes()).hexdigest(),'heldSha256':hashlib.sha256(after.read_bytes()).hexdigest()}))
