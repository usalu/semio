"""🔎 One natural PDF text-show operator with two separated matches."""
import hashlib,json,pathlib,sys
import pymupdf,pypdf
from pypdf.generic import NameObject,DictionaryObject,DecodedStreamObject,ContentStream
TEXT='a'*1000+'Needle'+'b'*33000+'Needle'+'c'*100

def verify(path):
 r=pypdf.PdfReader(path,strict=True);assert len(r.pages)==1
 ops=ContentStream(r.pages[0].get_contents(),r).operations
 shows=[args[0] for args,op in ops if op==b'Tj'];assert len(shows)==1 and str(shows[0])==TEXT
 py=r.pages[0].extract_text();assert py.count('Needle')==2
 with pymupdf.open(path) as d:
  assert len(d)==1;mu=d[0].get_text();assert mu.count('Needle')==2,(len(mu),mu.count('Needle'))
 return {'pages':1,'scalars':len(TEXT),'matches':2,'operators':1,'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'readers':['pymupdf','pypdf']}
def build(path):
 path.parent.mkdir(parents=True,exist_ok=True);w=pypdf.PdfWriter();page=w.add_blank_page(width=400,height=200)
 font=DictionaryObject({NameObject('/Type'):NameObject('/Font'),NameObject('/Subtype'):NameObject('/Type1'),NameObject('/BaseFont'):NameObject('/Helvetica')})
 page[NameObject('/Resources')]=DictionaryObject({NameObject('/Font'):DictionaryObject({NameObject('/F1'):w._add_object(font)})})
 stream=DecodedStreamObject();stream.set_data(('BT /F1 0.01 Tf 10 100 Td ('+TEXT+') Tj ET').encode('ascii'));page[NameObject('/Contents')]=w._add_object(stream)
 with path.open('wb') as f:w.write(f)
 return verify(path)
if __name__=='__main__':
 p=pathlib.Path(sys.argv[2]);print(json.dumps(build(p) if sys.argv[1]=='fixture' else verify(p)))
