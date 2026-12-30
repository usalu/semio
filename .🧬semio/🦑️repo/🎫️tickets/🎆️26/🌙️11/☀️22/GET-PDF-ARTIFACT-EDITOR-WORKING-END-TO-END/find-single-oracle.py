import hashlib,json,pathlib,sys
import fitz
from pypdf import PdfReader
mode,path=sys.argv[1:];path=pathlib.Path(path)
if mode in ('fixture','reference'):
 text='target first target last' if mode=='fixture' else 'target first  last'
 with fitz.open() as doc:doc.new_page(width=240,height=120).insert_text((20,40),text);doc.save(path,no_new_id=True)
expected={'fixture':'target first target last','source':'target first target last','reference':'target first  last','result':'target first  last'}[mode]
with fitz.open(path) as doc:assert len(doc)==1;mu=doc[0].get_text().rstrip('\n')
r=PdfReader(path,strict=True);assert len(r.pages)==1;py=r.pages[0].extract_text().rstrip('\n');assert mu==py==expected,(mu,py,expected)
data=path.read_bytes();print(json.dumps({'stage':'source' if mode in ('fixture','source') else 'result','readers':['pypdf','pymupdf'],'text':py,'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()}))
