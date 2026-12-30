import io, json, pathlib, sys
import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DecodedStreamObject, DictionaryObject, NameObject, NumberObject, RectangleObject, TextStringObject

def n(s): return NameObject('/'+s)
def build(unison, selected):
 w=PdfWriter();page=w.add_blank_page(150,100)
 field=DictionaryObject({n('FT'):n('Btn'),n('T'):TextStringObject('group'),n('Ff'):NumberObject((1<<15)|((1<<25) if unison else 0)),n('V'):n('Shared'),n('Kids'):ArrayObject()});parent=w._add_object(field)
 def ap(on):
  a=DecodedStreamObject();a.update({n('Type'):n('XObject'),n('Subtype'):n('Form'),n('BBox'):RectangleObject([0,0,12,12])});a.set_data(b'0 g 2 2 8 8 re f' if on else b'');return w._add_object(a)
 on,off=ap(True),ap(False)
 for i in range(2):
  x=20+30*i;widget=DictionaryObject({n('Type'):n('Annot'),n('Subtype'):n('Widget'),n('Rect'):RectangleObject([x,20,x+12,32]),n('Parent'):parent,n('AS'):n('Shared' if i in selected else 'Off'),n('AP'):DictionaryObject({n('N'):DictionaryObject({n('Shared'):on,n('Off'):off})})});field[n('Kids')].append(w._add_object(widget))
 page[n('Annots')]=field[n('Kids')];w._root_object[n('AcroForm')]=w._add_object(DictionaryObject({n('Fields'):ArrayObject([parent])}));out=io.BytesIO();w.write(out);return out.getvalue()

def check(data, unison, selected):
 r=PdfReader(io.BytesIO(data),strict=True);f=r.get_fields()['group'];kids=f['/Kids'];assert f['/V']=='/Shared' and bool(f['/Ff']&(1<<25))==unison
 want=['/Shared' if i in selected else '/Off' for i in range(2)]
 assert [x.get_object()['/AS'] for x in kids]==want
 for k in kids: assert set(k.get_object()['/AP']['/N'].keys())=={'/Off','/Shared'}
 with pymupdf.open(stream=data,filetype='pdf') as d:
  assert [d.xref_get_key(k.idnum,'AS')[1] for k in kids]==want
  for k in kids:
   kind, normal=d.xref_get_key(k.idnum,'AP/N');assert kind=='dict' and '/Shared' in normal and '/Off' in normal
  pix=d[0].get_pixmap(alpha=False);samples=pix.samples;stride=pix.stride;channels=pix.n
  # PDF y=20..32 becomes image y=68..80; black center appears only in selected widget.
  ink=[samples[74*stride+x*channels]<100 for x in (26,56)]
  assert ink==[i in selected for i in range(2)],ink
 return want

if __name__=='__main__':
 out=pathlib.Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
 for unison,selected in [(False,{0}),(False,{1}),(True,{0,1})]:
  data=build(unison,selected);name=('unison' if unison else 'single-'+str(next(iter(selected))))+'.pdf';(out/name).write_bytes(data);print(name,check(data,unison,selected))

 # Wrong addressed widget and accidentally unified selection must not satisfy the intended single-widget witness.
 for data,unison,selected in [(build(False,{0}),False,{1}),(build(False,{0,1}),False,{1}),(build(True,{1}),True,{0,1})]:
  try: check(data,unison,selected)
  except AssertionError: pass
  else: raise AssertionError('invalid widget appearance accepted')
 print('three wrong-selection controls rejected')
