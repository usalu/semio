import hashlib,json,sys
from pathlib import Path
import pypdf,pymupdf
from pypdf.generic import DecodedStreamObject,NameObject

def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def fixture(p):
 w=pypdf.PdfWriter();page=w.add_blank_page(200,160);s=DecodedStreamObject();s.set_data(b'q 1 0 0 1 .5 .5 cm 1 0 0 rg 200 160 -200 -160 re f Q q 50.25 30.25 60 40 re W n 0 0 1 rg 30 10 100 80 re f Q');page[NameObject('/Contents')]=w._add_object(s)
 with p.open('wb') as f:w.write(f)
 reader=pypdf.PdfReader(p,strict=True);operations=reader.pages[0].get_contents().operations;ops=[op for _,op in operations];assert ops==[b'q',b'cm',b'rg',b're',b'f',b'Q',b'q',b're',b'W',b'n',b'rg',b're',b'f',b'Q']
 assert [float(v) for v in operations[1][0]]==[1,0,0,1,.5,.5] and [float(v) for v in operations[3][0]]==[200,160,-200,-160] and [float(v) for v in operations[7][0]]==[50.25,30.25,60,40]
 with pymupdf.open(p) as d:
  assert len(d)==1 and (d[0].rect.width,d[0].rect.height)==(200,160)
  pix=d[0].get_pixmap(alpha=False);assert pix.pixel(70,110)[:3]==(0,0,255) and pix.pixel(20,110)[:3]==(255,0,0) and pix.pixel(70,70)[:3]==(255,0,0)
 return {'sha256':digest(p),'pages':1,'size':[200,160],'operators':True,'readers':['pypdf','pymupdf']}
def saved(source,p,metadata=False):
 a=pypdf.PdfReader(source,strict=True);b=pypdf.PdfReader(p,strict=True);assert len(a.pages)==len(b.pages)==1
 assert list(a.pages[0].mediabox)==list(b.pages[0].mediabox) and a.pages[0].extract_text()==b.pages[0].extract_text()
 if metadata: assert dict(a.metadata or {})==dict(b.metadata or {})
 with pymupdf.open(source) as x,pymupdf.open(p) as y:
  left,right=x[0].get_pixmap(alpha=False),y[0].get_pixmap(alpha=False);assert (left.width,left.height,left.samples)==(right.width,right.height,right.samples)
 return {'sha256':digest(p),'pixelsEqual':True,'metadataEqual':metadata,'size':[200,160],'readers':['pypdf','pymupdf']}
def png(p):
 pix=pymupdf.Pixmap(p.read_bytes());assert (pix.width,pix.height)==(417,334)
 samples=[]
 for x,y,want in [(70,110,(0,0,255)),(20,110,(255,0,0)),(70,70,(255,0,0)),(120,110,(255,0,0))]:
  actual=pix.pixel(round(x*150/72),round(y*150/72))[:3];assert all(abs(a-b)<=5 for a,b in zip(actual,want)),(actual,want);samples.append(list(actual))
 return {'sha256':digest(p),'size':[417,334],'samples':samples,'reader':'pymupdf'}
if __name__=='__main__':
 mode=sys.argv[1];print(json.dumps(fixture(Path(sys.argv[2])) if mode=='fixture' else saved(Path(sys.argv[2]),Path(sys.argv[3]),mode=='stable') if mode in ('saved','stable') else png(Path(sys.argv[2])) if mode=='png' else (_ for _ in ()).throw(ValueError('unknown mode'))))
