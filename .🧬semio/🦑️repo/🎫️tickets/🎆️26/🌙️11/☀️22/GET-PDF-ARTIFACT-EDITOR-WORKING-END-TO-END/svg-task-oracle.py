import hashlib,json,sys,xml.etree.ElementTree as ET
from pathlib import Path
import pypdf,pymupdf

def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def color(i):return (255,0,0) if i%2==0 else (0,0,255)
def fixture(p):
 d=pymupdf.open()
 for i in range(20):
  page=d.new_page(width=100,height=80);c=(1,0,0) if i%2==0 else (0,0,1);page.draw_rect((0,0,100,80),color=c,fill=c)
 d.save(p);d.close();r=pypdf.PdfReader(p,strict=True)
 with pymupdf.open(p) as doc:
  assert len(r.pages)==len(doc)==20
  for i,page in enumerate(doc):
   assert tuple(float(v) for v in r.pages[i].mediabox)==(0,0,100,80) and b're' in [op for _,op in r.pages[i].get_contents().operations]
   assert page.get_pixmap(alpha=False).pixel(50,40)[:3]==color(i)
 return {'sha256':digest(p),'pages':20,'size':[100,80],'readers':['pypdf','pymupdf']}
def svg(p):
 data=p.read_bytes();assert len(data)<=2_000_000;root=ET.fromstring(data)
 assert root.tag=='{http://www.w3.org/2000/svg}svg' and [float(v) for v in root.attrib['viewBox'].replace(',',' ').split()]==[0,0,100,1904]
 for name,expected in [('width',100),('height',1904)]:assert float(root.attrib[name].removesuffix('pt').removesuffix('px'))==expected
 with pymupdf.open(stream=data,filetype='svg') as doc:
  pix=doc[0].get_pixmap(alpha=False);assert (pix.width,pix.height)==(100,1904)
  for i in range(20):
   got=pix.pixel(50,i*96+40)[:3];assert all(abs(a-b)<=5 for a,b in zip(got,color(i)))
   if i<19:assert all(v>=250 for v in pix.pixel(50,i*96+88)[:3])
 return {'sha256':digest(p),'pages':20,'size':[100,1904],'pageSamples':20,'gapSamples':19,'reader':'pymupdf'}
if __name__=='__main__':print(json.dumps({'fixture':fixture,'svg':svg}[sys.argv[1]](Path(sys.argv[2]))))
