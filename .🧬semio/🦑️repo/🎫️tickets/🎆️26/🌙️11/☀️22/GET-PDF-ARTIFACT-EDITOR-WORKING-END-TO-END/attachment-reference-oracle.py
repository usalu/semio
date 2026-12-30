import io,re
from pypdf import PdfReader,PdfWriter
from pypdf.generic import DictionaryObject,NameObject,TextStringObject,DecodedStreamObject,ArrayObject,NumberObject
import fitz

def n(s): return NameObject('/'+s)
def txt(s): return TextStringObject(s)
def create(kind, remove):
 w=PdfWriter();page=w.add_blank_page(width=200,height=100)
 def attachment(label,content):
  stream=DecodedStreamObject();stream.set_data(content);stream[n('Type')]=n('EmbeddedFile');stream_ref=w._add_object(stream)
  return w._add_object(DictionaryObject({n('Type'):n('Filespec'),n('F'):txt(label),n('UF'):txt(label),n('EF'):DictionaryObject({n('F'):stream_ref,n('UF'):stream_ref})}))
 held=attachment('held.txt',b'held: exact bytes');sibling=attachment('sibling.txt',b'sibling: exact bytes')
 pairs=[]
 for label,ref in [('held.txt',held),('sibling.txt',sibling)]:
  if label != remove:pairs.extend([txt(label),ref])
 w._root_object[n('Names')]=DictionaryObject({n('EmbeddedFiles'):DictionaryObject({n('Names'):ArrayObject(pairs)})})
 action=w._add_object(DictionaryObject({n('S'):n('Launch'),n('F'):held}))
 if kind=='annotation':
  ann=w._add_object(DictionaryObject({n('Type'):n('Annot'),n('Subtype'):n('FileAttachment'),n('Rect'):ArrayObject([NumberObject(0),NumberObject(0),NumberObject(12),NumberObject(12)]),n('FS'):held}));page[n('Annots')]=ArrayObject([ann]);owner=ann.idnum;path='FS'
 elif kind=='outline':
  root=w._add_object(DictionaryObject({n('Type'):n('Outlines')}));item=w._add_object(DictionaryObject({n('Title'):txt('attachment'),n('Parent'):root,n('A'):action}));root.get_object().update({n('First'):item,n('Last'):item,n('Count'):NumberObject(1)});w._root_object[n('Outlines')]=root;owner=item.idnum;path='A/F'
 elif kind=='outline-next':
  root=w._add_object(DictionaryObject({n('Type'):n('Outlines')}));item=w._add_object(DictionaryObject({n('Title'):txt('attachment'),n('Parent'):root,n('A'):DictionaryObject({n('S'):n('Named'),n('N'):n('NextPage'),n('Next'):action})}));root.get_object().update({n('First'):item,n('Last'):item,n('Count'):NumberObject(1)});w._root_object[n('Outlines')]=root;owner=item.idnum;path='A/Next/F'
 elif kind=='open':w._root_object[n('OpenAction')]=action;owner=w._root_object.indirect_reference.idnum;path='OpenAction/F'
 else:w._root_object[n('OpenAction')]=DictionaryObject({n('S'):n('Named'),n('N'):n('NextPage'),n('Next'):action});owner=w._root_object.indirect_reference.idnum;path='OpenAction/Next/F'
 out=io.BytesIO();w.write(out);return out.getvalue(),held.idnum,sibling.idnum,owner,path

for kind in ['annotation','outline','outline-next','open','open-next']:
 for remove in [None,'sibling.txt','held.txt']:
  data,held,sibling,owner,path=create(kind,remove);r=PdfReader(io.BytesIO(data));root=r.trailer['/Root'];pairs=root['/Names']['/EmbeddedFiles']['/Names'];names=[str(pairs[i]) for i in range(0,len(pairs),2)];expected=[v for v in ['held.txt','sibling.txt'] if v!=remove];assert names==expected,(kind,remove,names)
  if kind=='annotation': fs=r.pages[0]['/Annots'][0].get_object()['/FS']
  elif kind.startswith('outline'):
   a=root['/Outlines']['/First']['/A'];fs=(a['/Next'] if kind.endswith('next') else a)['/F']
  else:
   a=root['/OpenAction'];fs=(a['/Next'] if kind.endswith('next') else a)['/F']
  assert fs.indirect_reference.idnum==held and fs['/EF']['/F'].get_data()==b'held: exact bytes'
  doc=fitz.open(stream=data,filetype='pdf');t,v=doc.xref_get_key(owner,path);assert t=='xref' and int(v.split()[0])==held,(kind,remove,t,v);t,v=doc.xref_get_key(held,'F');assert t=='string' and v=='held.txt',(t,v);doc.close()
  assert (remove!='held.txt')==(held in [pairs[i].idnum for i in range(1,len(pairs),2)])
print('15 dual-reader attachment graph cases passed: five reference paths with unchanged, safe sibling removal, and referenced-name removal negative control')
