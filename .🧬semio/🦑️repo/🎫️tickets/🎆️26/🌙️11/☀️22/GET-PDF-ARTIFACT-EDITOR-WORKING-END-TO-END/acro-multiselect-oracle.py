import io
from pypdf import PdfWriter, PdfReader
from pypdf.generic import DictionaryObject, NameObject, TextStringObject, ArrayObject, NumberObject
import fitz

def name(s): return NameObject('/'+s)
def txt(s): return TextStringObject(s)
def create(values, indices):
 w=PdfWriter();page=w.add_blank_page(width=200,height=100)
 f=DictionaryObject({name('FT'):name('Ch'),name('T'):txt('choice'),name('Ff'):NumberObject(1<<21),name('Opt'):ArrayObject([ArrayObject([txt('a,b'),txt('Comma')]),ArrayObject([txt('c'),txt('Other')])])})
 if values: f[name('V')]=ArrayObject([txt(v) for v in values]) if len(values)>1 else txt(values[0])
 if indices: f[name('I')]=ArrayObject([NumberObject(i) for i in indices])
 ref=w._add_object(f);w._root_object[name('AcroForm')]=w._add_object(DictionaryObject({name('Fields'):ArrayObject([ref])}))
 out=io.BytesIO();w.write(out);return out.getvalue(),ref.idnum
for values,indices in [(['a,b','c'],[0,1]),(['a,b'],[0]),([],[])]:
 data,number=create(values,indices);r=PdfReader(io.BytesIO(data));field=r.get_fields()['choice'];v=field.get('/V');assert ([] if v is None else list(v) if isinstance(v,ArrayObject) else [str(v)])==values
 raw=r.trailer['/Root']['/AcroForm']['/Fields'][0].get_object();assert [int(i) for i in raw.get('/I',[])]==indices
 doc=fitz.open(stream=data,filetype='pdf');kind,wire=doc.xref_get_key(number,'V');ikind,ivalue=doc.xref_get_key(number,'I')
 assert (kind=='null') == (not values),(kind,wire)
 assert (ikind=='null') == (not indices),(ikind,ivalue)
 if values: assert 'a,b' in wire,(kind,wire)
 if len(values)>1: assert 'c' in wire and kind=='array',(kind,wire)
 if indices: assert ikind=='array' and all(str(i) in ivalue for i in indices),(ikind,ivalue)
 doc.close()
print('3 pypdf/MuPDF multi-choice value and index fixtures passed')


def duplicate_file(values, indices):
 w=PdfWriter();w.add_blank_page(width=200,height=100)
 f=DictionaryObject({name('FT'):name('Ch'),name('T'):txt('duplicates'),name('Ff'):NumberObject(1<<21),name('Opt'):ArrayObject([ArrayObject([txt('same'),txt('First')]),ArrayObject([txt('same'),txt('Second')]),ArrayObject([txt('other'),txt('Third')])])})
 if values: f[name('V')]=ArrayObject([txt(v) for v in values]) if len(values)>1 else txt(values[0])
 if indices is not None: f[name('I')]=ArrayObject([NumberObject(i) for i in indices])
 ref=w._add_object(f);w._root_object[name('AcroForm')]=w._add_object(DictionaryObject({name('Fields'):ArrayObject([ref])}))
 out=io.BytesIO();w.write(out);return out.getvalue(),ref.idnum

def verify_duplicate(values, indices, expected_valid):
 data,number=duplicate_file(values,indices);raw=PdfReader(io.BytesIO(data)).trailer['/Root']['/AcroForm']['/Fields'][0].get_object()
 opts=[(str(x[0]),str(x[1])) for x in raw['/Opt']];assert opts==[('same','First'),('same','Second'),('other','Third')]
 actual_value=raw.get('/V');actual_values=[] if actual_value is None else list(map(str,actual_value)) if isinstance(actual_value,ArrayObject) else [str(actual_value)]
 actual_indices=None if '/I' not in raw else [int(i) for i in raw['/I']]
 assert actual_values==values and actual_indices==indices
 doc=fitz.open(stream=data,filetype='pdf');vk,v=doc.xref_get_key(number,'V');ik,i=doc.xref_get_key(number,'I');ok,o=doc.xref_get_key(number,'Opt')
 assert ok=='array' and all(s in o for s in ['First','Second','Third'])
 assert (vk=='null') == (not values)
 assert (ik=='null') == (indices is None)
 if indices is not None: assert ik=='array' and [int(x) for x in i.strip('[]').split()]==indices,(ik,i)
 if values: assert v.count('same')==values.count('same') and v.count('other')==values.count('other'),(vk,v)
 valid=indices is None and not values or indices is not None and indices==sorted(set(indices)) and all(0<=idx<len(opts) for idx in indices) and [opts[idx][0] for idx in indices]==values
 assert valid==expected_valid,(values,indices,valid);doc.close()
for values,indices in [(['same'],[1]),(['same','same'],[0,1]),(['same','other'],[1,2]),([],None)]: verify_duplicate(values,indices,True)
for values,indices in [(['same'],[2]),(['same','same'],[1,0]),(['same'],[1,1]),(['same'],[3]),(['same','other'],[1])]: verify_duplicate(values,indices,False)
print('4 duplicate-export slot cases and 5 malformed/mismatched index controls passed with pypdf and MuPDF')
