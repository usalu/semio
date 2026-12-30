"""🎨 Independent visual change fixture with unchanged text and neighbor."""
import hashlib,json,pathlib,sys
import pymupdf,pypdf
from pypdf.generic import ContentStream
BOX=(30,60,90,100); NEIGHBOR=(130,60,180,100)
def build(path,after):
 d=pymupdf.open()
 for n in range(2):
  page=d.new_page(width=240,height=180);page.insert_text((20,30),'SAME TEXT PAGE '+str(n+1))
  if n==0:
   page.draw_rect(BOX,color=None,fill=(0,0,1) if after else (1,0,0),overlay=True)
   page.draw_rect(NEIGHBOR,color=None,fill=(0,0.6,0),overlay=True)
  else:page.draw_rect((40,65,90,105),color=None,fill=(0,0,0),overlay=True)
 d.save(path,deflate=True);d.close()
def inspect(path):
 r=pypdf.PdfReader(path,strict=True);d=pymupdf.open(path);assert len(r.pages)==len(d)==2
 rasters=[]; texts=[]
 for i in range(2):
  a=d[i].get_text().strip();b=r.pages[i].extract_text().strip();assert a==b=='SAME TEXT PAGE '+str(i+1);texts.append(a)
  assert (float(r.pages[i].mediabox.width),float(r.pages[i].mediabox.height))==(240,180)
  assert tuple(d[i].mediabox)==(0.0,0.0,240.0,180.0)
  pix=d[i].get_pixmap(matrix=pymupdf.Matrix(1,1),colorspace=pymupdf.csRGB,alpha=False);assert (pix.width,pix.height)==(240,180);rasters.append(bytes(pix.samples))
 ops=ContentStream(r.pages[0].get_contents(),r).operations
 rectangles=[tuple(float(x) for x in args) for args,op in ops if op==b're']
 assert (30.0,80.0,60.0,40.0) in rectangles and (130.0,80.0,50.0,40.0) in rectangles,rectangles
 d.close();return texts,rasters
def check(a,b):
 ta,pa=inspect(a);tb,pb=inspect(b);assert ta==tb
 changed=[]
 for y in range(180):
  for x in range(240):
   i=(y*240+x)*3
   if pa[0][i:i+3]!=pb[0][i:i+3]:changed.append((x,y))
 assert changed and pa[1]==pb[1]
 bounds=[min(x for x,y in changed),min(y for x,y in changed),max(x for x,y in changed)+1,max(y for x,y in changed)+1]
 assert bounds==list(BOX),bounds
 for x,y in [(60,80),(150,80)]:
  i=(y*240+x)*3
  if x==60:assert pa[0][i:i+3]==b'\xff\x00\x00' and pb[0][i:i+3]==b'\x00\x00\xff'
  else:assert pa[0][i:i+3]==pb[0][i:i+3] and pa[0][i:i+3][1]>100
 return {'pages':2,'sameText':True,'bounds':bounds,'pixelsChanged':len(changed),'neighbor':list(NEIGHBOR),'readers':['pymupdf','pypdf'],'beforeSha256':hashlib.sha256(a.read_bytes()).hexdigest(),'afterSha256':hashlib.sha256(b.read_bytes()).hexdigest()}
if __name__=='__main__':
 folder=pathlib.Path(sys.argv[2]);folder.mkdir(parents=True,exist_ok=True)
 if sys.argv[1]=='fixture':build(folder/'before.pdf',False);build(folder/'after.pdf',True)
 print(json.dumps(check(folder/'before.pdf',folder/'after.pdf')))
