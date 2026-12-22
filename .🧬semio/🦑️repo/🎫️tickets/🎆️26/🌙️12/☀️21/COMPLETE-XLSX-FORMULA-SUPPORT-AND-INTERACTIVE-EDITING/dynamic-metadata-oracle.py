"""Validate workbook and language-neutral metadata independently using ElementTree."""
from pathlib import Path
from xml.etree import ElementTree as ET
import json, zipfile
root=Path(__file__).resolve().parents[7]
fixture=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧬️dynamic-array-metadata.json"
ns={'s':'http://schemas.openxmlformats.org/spreadsheetml/2006/main','d':'http://schemas.microsoft.com/office/spreadsheetml/2017/dynamicarray'}
def indices(xml):
 r=ET.fromstring(xml);types=r.find('s:metadataTypes',ns);cells=r.find('s:cellMetadata',ns);out=[]
 for i,b in enumerate(cells,1):
  for rc in b.findall('s:rc',ns):
   t=types[int(rc.get('t'))-1]
   if t.get('name')!='XLDAPR':continue
   future=next(x for x in r.findall('s:futureMetadata',ns) if x.get('name')=='XLDAPR')
   node=future[int(rc.get('v'))].find('.//d:dynamicArrayProperties',ns)
   if node is not None and node.get('fDynamic') in ('1','true'):out.append(i)
 return out
for case in json.loads(fixture.read_text())['cases']:
 assert indices(case['metadataXml'])==case['dynamicIndices']
 if 'appendExpectedIndex' not in case:continue
 r=ET.fromstring(case['metadataXml']); types=r.find('s:metadataTypes',ns); cells=r.find('s:cellMetadata',ns)
 original=ET.tostring(r); kind=len(types)+1
 ET.SubElement(types,'{%s}metadataType'%ns['s'],{'name':'XLDAPR'});types.set('count',str(len(types)))
 future=ET.Element('{%s}futureMetadata'%ns['s'],{'name':'XLDAPR','count':'1'});book=ET.SubElement(future,'{%s}bk'%ns['s']);exts=ET.SubElement(book,'{%s}extLst'%ns['s']);ext=ET.SubElement(exts,'{%s}ext'%ns['s'],{'uri':'{bdbb8cdc-fa1e-496e-a857-3c3f30c029c3}'});ET.SubElement(ext,'{%s}dynamicArrayProperties'%ns['d'],{'fDynamic':'1'})
 r.insert(list(r).index(cells),future); book=ET.SubElement(cells,'{%s}bk'%ns['s']);ET.SubElement(book,'{%s}rc'%ns['s'],{'t':str(kind),'v':'0'});cells.set('count',str(len(cells)))
 assert indices(ET.tostring(r))==[case['appendExpectedIndex']]
 cells.remove(book);cells.set('count',str(len(cells)));r.remove(future);types.remove(types[-1]);types.set('count',str(len(types)))
 assert ET.tostring(r)==original
book=next(Path(__file__).parent.rglob('spill-reference-oracle.xlsx'))
with zipfile.ZipFile(book) as z:assert indices(z.read('xl/metadata.xml'))==[1]
print('Verified XlsxWriter metadata and independent non-dynamic predecessor fixture')
