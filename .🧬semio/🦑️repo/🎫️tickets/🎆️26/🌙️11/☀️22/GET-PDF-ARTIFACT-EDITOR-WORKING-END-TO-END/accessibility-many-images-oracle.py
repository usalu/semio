"""🖼️ Verify one shared visible image on each of seventy PDF pages."""
import hashlib,json,pathlib,sys,pymupdf,pypdf
from pypdf.generic import NameObject as N,DictionaryObject as D,NumberObject as I,DecodedStreamObject,ContentStream

def verify(path):
 r=pypdf.PdfReader(path,strict=True);d=pymupdf.open(path);assert len(r.pages)==len(d)==70
 refs=[]
 for i,p in enumerate(r.pages):
  x=p['/Resources']['/XObject']['/Im0'];image=x.get_object();assert image['/Subtype']=='/Image' and int(image['/Width'])==2 and int(image['/Height'])==2
  ops=ContentStream(p.get_contents(),r).operations;assert sum(op==b'Do' for _,op in ops)==1
  assert len(d[i].get_images(full=True))==1;refs.append(x.indirect_reference.idnum)
 assert len(set(refs))==1
 for n in (0,69):
  pix=d[n].get_pixmap(alpha=False);k=(60*pix.width+60)*pix.n;assert pix.samples[k]>200 and pix.samples[k+1]<30 and pix.samples[k+2]<30
 d.close();return {'pages':70,'imagesPerPage':1,'sharedImage':True,'firstPage':1,'lastPage':70,'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'readers':['pymupdf','pypdf']}
def build(path):
 path.parent.mkdir(parents=True,exist_ok=True);w=pypdf.PdfWriter();image=DecodedStreamObject();image.set_data(bytes([255,0,0])*4);image.update({N('/Type'):N('/XObject'),N('/Subtype'):N('/Image'),N('/Width'):I(2),N('/Height'):I(2),N('/ColorSpace'):N('/DeviceRGB'),N('/BitsPerComponent'):I(8)});ref=w._add_object(image)
 for _ in range(70):
  p=w.add_blank_page(width=200,height=200);p[N('/Resources')]=D({N('/XObject'):D({N('/Im0'):ref})});content=DecodedStreamObject();content.set_data(b'q 80 0 0 80 20 100 cm /Im0 Do Q');p[N('/Contents')]=w._add_object(content)
 with path.open('wb') as f:w.write(f)
 return verify(path)
if __name__=='__main__':
 p=pathlib.Path(sys.argv[2]);print(json.dumps(build(p) if sys.argv[1]=='fixture' else verify(p)))
