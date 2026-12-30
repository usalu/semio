"""📤 Independently inspect the paced export fixture and downloaded bytes."""
import hashlib,json,subprocess,sys,zipfile
from pathlib import Path
import pymupdf
from pypdf import PdfReader

here=Path(__file__).parent
vectors=json.loads((here/'paced-export-vectors.json').read_text())
rgb={'red':b'\xff\x00\x00','blue':b'\x00\x00\xff','green':b'\x00\xff\x00'}
def digest(path):
 data=path.read_bytes();return {'sha256':hashlib.sha256(data).hexdigest(),'bytes':len(data)}
def fixture(path):
 r=subprocess.run([sys.executable,str(here/'paced-export-oracle.py'),str(path)],capture_output=True,text=True)
 assert r.returncode==0,r.stderr
 return inspect(path)
def inspect(path):
 py=PdfReader(path,strict=True);assert not py.is_encrypted and len(py.pages)==3
 assert [p.extract_text().rstrip('\n') for p in py.pages]==vectors['texts']
 with pymupdf.open(path) as doc:
  assert [p.get_text().rstrip('\n') for p in doc]==vectors['texts']
  names=[];refs=[]
  for page in doc:
   info=page.get_image_info(xrefs=True);refs.append([item['xref'] for item in info]);names.append([next(n for n,v in rgb.items() if pymupdf.Pixmap(doc,item['xref']).samples[:3]==v) for item in info])
  assert names==vectors['images'] and refs[0][0]==refs[0][2]==refs[2][2] and refs[0][1]==refs[2][0] and len(set(refs[0]+refs[2]))==3,(names,refs)
 return {**digest(path),'pages':3,'texts':vectors['texts'],'images':names,'readers':['pypdf','pymupdf']}
def verify_text(path):
 data=path.read_bytes();expected=vectors['cases'][0]['text'].encode();assert data==expected,(data,expected)
 return {**digest(path),'utf8':data.decode(),'pages':[0,1,2]}
def verify_zip(path):
 expected=[('image-1-page-1.png','red'),('image-2-page-1.png','blue'),('image-3-page-3.png','green')]
 with zipfile.ZipFile(path) as archive:
  entries=archive.infolist();assert [x.filename for x in entries]==[x[0] for x in expected]
  for entry,(_,colour) in zip(entries,expected,strict=True):
   data=archive.read(entry);assert data.startswith(b'\x89PNG\r\n\x1a\n');image=pymupdf.Pixmap(data);assert (image.width,image.height)==(1,1) and image.samples[:3]==rgb[colour]
 return {**digest(path),'entries':[{'name':name,'colour':colour} for name,colour in expected]}
if __name__=='__main__':
 mode=sys.argv[1];p=Path(sys.argv[2]);result={'fixture':fixture,'inspect':inspect,'text':verify_text,'zip':verify_zip}[mode](p);print(json.dumps(result,ensure_ascii=False))
