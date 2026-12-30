import io,re
from pypdf import PdfReader, PdfWriter
from pypdf.generic import DictionaryObject, NameObject, NumberObject, FloatObject, ArrayObject, DecodedStreamObject, TextStringObject
import fitz

def name(s): return NameObject('/'+s)
def form(w,body):
 obj=DecodedStreamObject();obj.set_data(body);obj.update({name('Type'):name('XObject'),name('Subtype'):name('Form'),name('BBox'):ArrayObject([NumberObject(0),NumberObject(0),NumberObject(20),NumberObject(20)]),name('Resources'):DictionaryObject()});return w._add_object(obj)
w=PdfWriter();page=w.add_blank_page(width=200,height=100)
objects={k:form(w,v) for k,v in {'Ap0_0_On':b'0 0 1 rg 0 0 20 20 re f', 'Ap0_0_Off':b'1 0 0 rg 0 0 20 20 re f', 'Ap0_0_On_2':b'0 1 0 rg 0 0 20 20 re f', 'Ap0_0_Off_2':b'0 0 0 rg 0 0 20 20 re f'}.items()}
page[name('Resources')]=DictionaryObject({name('XObject'):DictionaryObject({name(k):v for k,v in objects.items()})})
widget=DictionaryObject({name('Type'):name('Annot'),name('Subtype'):name('Widget'),name('FT'):name('Btn'),name('T'):TextStringObject('test'),name('Rect'):ArrayObject([NumberObject(0),NumberObject(0),NumberObject(20),NumberObject(20)]),name('V'):name('Yes'),name('AS'):name('Yes'),name('AP'):DictionaryObject({name('N'):DictionaryObject({name('Yes'):objects['Ap0_0_On_2'],name('Off'):objects['Ap0_0_Off_2']})})})
ref=w._add_object(widget);page[name('Annots')]=ArrayObject([ref]);w._root_object[name('AcroForm')]=w._add_object(DictionaryObject({name('Fields'):ArrayObject([ref])}))
out=io.BytesIO();w.write(out);data=out.getvalue();reader=PdfReader(io.BytesIO(data));page=reader.pages[0];x=page['/Resources']['/XObject'];ap=page['/Annots'][0].get_object()['/AP']['/N'];
for key,obj in objects.items(): assert x['/'+key].indirect_reference.idnum==obj.idnum
assert ap['/Yes'].indirect_reference.idnum==objects['Ap0_0_On_2'].idnum and ap['/Off'].indirect_reference.idnum==objects['Ap0_0_Off_2'].idnum
assert len({obj.idnum for obj in objects.values()})==4
for key,body in [('Ap0_0_On',b'0 0 1 rg'),('Ap0_0_Off',b'1 0 0 rg'),('Ap0_0_On_2',b'0 1 0 rg'),('Ap0_0_Off_2',b'0 0 0 rg')]: assert body in x['/'+key].get_data()
doc=fitz.open(stream=data,filetype='pdf');page_no=doc.page_xref(0);kind,resources=doc.xref_get_key(page_no,'Resources/XObject');assert kind=='dict',(kind,resources)
for key,obj in objects.items(): assert re.search(r'/'+key+r'\s+'+str(obj.idnum)+r'\s+0\s+R',resources),(key,resources)
kind,appearances=doc.xref_get_key(ref.idnum,'AP/N');assert kind=='dict' and re.search(r'/Yes\s+'+str(objects['Ap0_0_On_2'].idnum)+r'\s+0\s+R',appearances) and re.search(r'/Off\s+'+str(objects['Ap0_0_Off_2'].idnum)+r'\s+0\s+R',appearances),(kind,appearances)
for key,obj in objects.items(): assert doc.xref_stream(obj.idnum)==x['/'+key].get_data()
doc.close();print('pypdf and MuPDF preserve four distinct original and suffixed button appearance streams')
