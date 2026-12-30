import hashlib,json,sys,xml.etree.ElementTree as ET
from pathlib import Path
import pypdf,pymupdf

def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def fixture(p):
 d=pymupdf.open()
 for colour in ((1,0,0),(0,0,1)):
  page=d.new_page(width=100,height=80);page.draw_rect((0,0,100,80),color=colour,fill=colour)
 d.save(p);d.close()
 reader=pypdf.PdfReader(p,strict=True)
 with pymupdf.open(p) as doc:
  assert len(reader.pages)==len(doc)==2
  for i,page in enumerate(doc):
   assert tuple(float(v) for v in reader.pages[i].mediabox)==(0,0,100,80)
   assert b're' in [op for _,op in reader.pages[i].get_contents().operations]
   pix=page.get_pixmap(alpha=False);assert pix.pixel(50,40)[:3]==((255,0,0) if i==0 else (0,0,255))
 return {'sha256':digest(p),'pages':2,'size':[100,80],'readers':['pypdf','pymupdf']}
def svg(p):
 data=p.read_bytes();assert len(data)<=2_000_000
 root=ET.fromstring(data);assert root.tag=='{http://www.w3.org/2000/svg}svg'
 assert float(root.attrib['width'].removesuffix('pt').removesuffix('px'))==100
 assert float(root.attrib['height'].removesuffix('pt').removesuffix('px'))==176
 assert [float(x) for x in root.attrib['viewBox'].replace(',',' ').split()]==[0,0,100,176]
 with pymupdf.open(stream=data,filetype='svg') as doc:
  pix=doc[0].get_pixmap(alpha=False);assert (pix.width,pix.height)==(100,176)
  for y,want in [(10,(255,0,0)),(40,(255,0,0)),(70,(255,0,0)),(88,(255,255,255)),(106,(0,0,255)),(136,(0,0,255)),(166,(0,0,255))]:
   for x in (20,50,80):
    got=pix.pixel(x,y)[:3];assert all(abs(a-b)<=5 for a,b in zip(got,want)),(x,y,got,want)
 return {'sha256':digest(p),'size':[100,176],'viewBox':[0,0,100,176],'regions':['red','gap','blue'],'samples':21,'reader':'pymupdf'}
if __name__=='__main__':print(json.dumps({'fixture':fixture,'svg':svg}[sys.argv[1]](Path(sys.argv[2]))))
