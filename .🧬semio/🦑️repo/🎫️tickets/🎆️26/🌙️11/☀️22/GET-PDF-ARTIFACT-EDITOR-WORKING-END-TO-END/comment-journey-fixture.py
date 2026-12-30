"""💬 Generate and independently verify the pagination journey PDF."""
import hashlib,json,sys
from pathlib import Path
import pymupdf
from pypdf import PdfReader,PdfWriter
from pypdf.generic import ArrayObject,DictionaryObject,FloatObject,NameObject,TextStringObject
p=Path(sys.argv[2])
if sys.argv[1]=='create':
 p.parent.mkdir(parents=True,exist_ok=True);w=PdfWriter()
 for page,count in enumerate((84,0)):
  sheet=w.add_blank_page(width=240,height=240);annots=ArrayObject()
  for i in range(count):
   for kind in ('Link','Text'):
    a=DictionaryObject({NameObject('/Type'):NameObject('/Annot'),NameObject('/Subtype'):NameObject('/'+kind),NameObject('/Rect'):ArrayObject([FloatObject(x) for x in (20,20,40,40)])})
    if kind=='Text':a[NameObject('/Contents')]=TextStringObject(f'Comment {page} {i}')
    annots.append(w._add_object(a))
  sheet[NameObject('/Annots')]=annots
 with p.open('wb') as f:w.write(f)
data=p.read_bytes();r=PdfReader(p,strict=True);assert len(r.pages)==2 and '/AcroForm' not in r.trailer['/Root']
rows=[(slot,str(ref.get_object().get('/Contents',''))) for slot,ref in enumerate(r.pages[0]['/Annots']) if ref.get_object()['/Subtype']=='/Text']
assert rows==[(2*i+1,f'Comment 0 {i}') for i in range(84)] and len(r.pages[1].get('/Annots',[]))==0
with pymupdf.open(stream=data,filetype='pdf') as d:
 refs=d[0].annot_xrefs();assert [(i,k) for i,(_,k,_) in enumerate(refs) if k==pymupdf.PDF_ANNOT_TEXT]==[(2*i+1,pymupdf.PDF_ANNOT_TEXT) for i in range(84)]
 for i in (0,39,40,79,80,83):assert d.xref_get_key(refs[2*i+1][0],'Contents')[1]==f'Comment 0 {i}'
print(json.dumps({'sha256':hashlib.sha256(data).hexdigest(),'bytes':len(data),'pages':2,'count':84,'slot83':167,'readers':['pypdf','pymupdf']}))
