import sys
from pathlib import Path
from pypdf import PdfWriter, PdfReader
from pypdf.generic import DictionaryObject, NameObject, TextStringObject, NumberObject, ArrayObject
import fitz

out = Path(sys.argv[1])
explicit_zero = len(sys.argv) > 2 and sys.argv[2] == 'zero'
w = PdfWriter()
p = w.add_blank_page(width=200, height=200)
parent = DictionaryObject({NameObject('/T'):TextStringObject('parent'),NameObject('/FT'):NameObject('/Tx'),NameObject('/Ff'):NumberObject(1)})
pr = w._add_object(parent)
child = DictionaryObject({NameObject('/T'):TextStringObject('child'),NameObject('/Parent'):pr,NameObject('/Subtype'):NameObject('/Widget'),NameObject('/Type'):NameObject('/Annot'),NameObject('/Rect'):ArrayObject([NumberObject(20),NumberObject(30),NumberObject(180),NumberObject(60)]),NameObject('/V'):TextStringObject('Original')})
if explicit_zero: child[NameObject('/Ff')] = NumberObject(0)
cr = w._add_object(child)
parent[NameObject('/Kids')] = ArrayObject([cr])
p[NameObject('/Annots')] = ArrayObject([cr])
w._root_object[NameObject('/AcroForm')] = w._add_object(DictionaryObject({NameObject('/Fields'):ArrayObject([pr])}))
with out.open('wb') as f: w.write(f)
r = PdfReader(out, strict=True)
parent = r.trailer['/Root']['/AcroForm']['/Fields'][0].get_object()
child = parent['/Kids'][0].get_object()
assert parent['/Ff'] == 1 and child['/Parent'].get_object()['/Ff'] == 1
assert (child.get('/Ff') == 0) if explicit_zero else ('/Ff' not in child)
doc = fitz.open(out)
widget = next(doc[0].widgets())
assert bool(widget.field_flags & 1) != explicit_zero and widget.field_name == 'parent.child'
print('pypdf parent/child inheritance and MuPDF effective readonly passed')
