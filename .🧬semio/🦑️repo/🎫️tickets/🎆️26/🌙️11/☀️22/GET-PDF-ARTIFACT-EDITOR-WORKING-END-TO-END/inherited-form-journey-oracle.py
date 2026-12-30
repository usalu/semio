"""📋 Create and independently inspect inherited AcroForm text widgets."""
import hashlib,json,sys
from pathlib import Path
import pymupdf
from pypdf import PdfReader,PdfWriter
from pypdf.generic import ArrayObject,DictionaryObject,NameObject,NumberObject,TextStringObject

p=Path(sys.argv[2])
if sys.argv[1]=='create':
 p.parent.mkdir(parents=True,exist_ok=True)
 d=pymupdf.open();page=d.new_page(width=300,height=300)
 refs=[]
 for name,y,value in [('locked',20,'Locked original'),('editable',80,'Editable original')]:
  widget=pymupdf.Widget();widget.field_type=pymupdf.PDF_WIDGET_TYPE_TEXT;widget.field_name=name;widget.field_value=value;widget.rect=pymupdf.Rect(20,y,200,y+20);widget.text_fontsize=12
  refs.append(page.add_widget(widget).xref)
 draft=p.with_name('inherited-draft.pdf');d.save(draft);d.close()
 w=PdfWriter(clone_from=draft);annots=w.pages[0]['/Annots'];parent=DictionaryObject({NameObject('/T'):TextStringObject('parent'),NameObject('/FT'):NameObject('/Tx'),NameObject('/Ff'):NumberObject(1),NameObject('/Kids'):ArrayObject(list(annots))});parent_ref=w._add_object(parent)
 for i,ref in enumerate(annots):
  obj=ref.get_object();obj[NameObject('/Parent')]=parent_ref;obj.pop('/FT',None);obj.pop('/Ff',None)
  if i==1:obj[NameObject('/Ff')]=NumberObject(0)
 w.root_object[NameObject('/AcroForm')]=w._add_object(DictionaryObject({NameObject('/Fields'):ArrayObject([parent_ref])}))
 with p.open('wb') as out:w.write(out)
 draft.unlink()
expected=sys.argv[3] if len(sys.argv)>3 else 'Editable original'
r=PdfReader(p,strict=True);assert len(r.pages)==1 and not r.is_encrypted
annots=r.pages[0]['/Annots'];assert len(annots)==2
result=[]
for slot,ref in enumerate(annots):
 obj=ref.get_object();chain=[];cur=obj
 while cur:
  chain.append(cur)
  cur=cur.get('/Parent');cur=cur.get_object() if cur else None
  assert len(chain)<8
 name='.'.join(str(x['/T']) for x in reversed(chain) if '/T' in x)
 flags=next((int(x['/Ff']) for x in chain if '/Ff' in x),0)
 value=next((str(x['/V']) for x in chain if '/V' in x),'')
 result.append((slot,name,flags,value))
assert result==[(0,'parent.locked',1,'Locked original'),(1,'parent.editable',0,expected)],result
if sys.argv[1]=='create':assert '/Ff' not in annots[0].get_object() and annots[1].get_object().get('/Ff')==0
with pymupdf.open(p) as doc:
 widgets=list(doc[0].widgets());assert len(widgets)==2
 got=[(i,w.field_name,w.field_flags & 1,w.field_value) for i,w in enumerate(widgets)]
 assert got==result,got
raw=p.read_bytes();print(json.dumps({'sha256':hashlib.sha256(raw).hexdigest(),'bytes':len(raw),'pages':1,'widgets':[{'slot':i,'name':n,'flags':f,'value':v} for i,n,f,v in result],'readers':['pypdf','pymupdf']}))
