import sys,json,hashlib,zipfile,io
from pathlib import Path
import pymupdf,pypdf

def digest(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def fixture(p):
 d=pymupdf.open()
 for n in range(2):
  page=d.new_page(width=612,height=792)
  page.insert_text((72,72),f'PROGRESS PAGE {n+1}')
  page.draw_rect((60,100,180,220),color=None,fill=(0,0,1) if n==0 else (0,1,0))
  for i in range(300):
   x=220+(i%20)*15; y=110+(i//20)*20
   page.draw_circle((x,y),5,color=(0.2,0.3,0.4),fill=(0.8,0.7,0.2))
 d.save(p);d.close()
 a=pypdf.PdfReader(p,strict=True);b=pymupdf.open(p);assert len(a.pages)==len(b)==2
 for i in range(2):
  assert f'PROGRESS PAGE {i+1}' in a.pages[i].extract_text() and f'PROGRESS PAGE {i+1}' in b[i].get_text()
  pix=b[i].get_pixmap(alpha=False);assert pix.pixel(100,150)[:3]==((0,0,255) if i==0 else (0,255,0))
 return {'sha256':digest(p),'pages':2,'readers':['pypdf','pymupdf'],'blue':[0,0,255]}
def bundle(p):
 with zipfile.ZipFile(p) as z:
  names=z.namelist();assert len(names)==2 and len(set(names))==2 and all(n.lower().endswith('.png') for n in names)
  pixels=[]
  for i,name in enumerate(names):
   data=z.read(name); assert len(data)<16*1024*1024
   pix=pymupdf.Pixmap(data);assert (pix.width,pix.height)==(1275,1650)
   pixel=list(pix.pixel(round(100*150/72),round(150*150/72))[:3]);assert pixel==([0,0,255] if i==0 else [0,255,0]);pixels.append(pixel)
 return {'sha256':digest(p),'pages':2,'names':names,'pixels':pixels,'width':1275,'height':1650}
def neutral(folder):
 folder.mkdir(parents=True,exist_ok=True);pdf=folder/'source.pdf';a=fixture(pdf)
 with pymupdf.open(pdf) as doc, zipfile.ZipFile(folder/'control.zip','w') as z:
  for i,page in enumerate(doc): z.writestr(f'page-{i+1}.png',page.get_pixmap(matrix=pymupdf.Matrix(150/72,150/72),alpha=False).tobytes('png'))
 return {'fixture':a,'success':bundle(folder/'control.zip')}
print(json.dumps({'fixture':fixture,'bundle':bundle,'neutral':neutral}[sys.argv[1]](Path(sys.argv[2]))))
