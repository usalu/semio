import io, json, zipfile
from pathlib import Path
from xml.dom import minidom
from openpyxl import Workbook, load_workbook
fixture=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️workbook-formulas/🧪️tests/cache-invalidation.json')
for case in json.loads(fixture.read_text())['cases']:
    node=minidom.parseString(case['before']).documentElement
    original=node.toxml(); attrs=[(node.attributes.item(i).name,node.attributes.item(i).value) for i in range(node.attributes.length)]
    captured=[(i,child.cloneNode(True)) for i,child in enumerate(node.childNodes) if child.nodeType==child.ELEMENT_NODE and child.namespaceURI is None and child.localName in ('v','is')]
    if case['removeType'] and node.hasAttribute('t'): node.removeAttribute('t')
    for i,_ in reversed(captured): node.removeChild(node.childNodes[i])
    assert node.toxml()==minidom.parseString(case['after']).documentElement.toxml(),case['name']
    for i,child in captured:
        node.insertBefore(child,node.childNodes[i] if i<len(node.childNodes) else None)
    while node.attributes.length: node.removeAttributeNode(node.attributes.item(0))
    for name,value in attrs: node.setAttribute(name,value)
    assert node.toxml()==original,case['name']
alignment=fixture.with_name('cache-inverse-alignment.json')
for case in json.loads(alignment.read_text())['cases']:
    node=minidom.parseString(case['xml']).documentElement
    attrs=[node.attributes.item(i).name for i in range(node.attributes.length)]
    cached=[i for i,child in enumerate(node.childNodes) if child.nodeType==child.ELEMENT_NODE and child.namespaceURI is None and child.localName in ('v','is')]
    expected_child=cached[0] if cached else None
    if case['removeType'] and 't' in attrs:
        valid=case['removed']==['t'] and case['order']==[name for name in attrs if name!='t']
    else:
        valid=case['removed'] is None and case['order'] is None
    assert (valid and case['child']==expected_child)==case['valid'],case['name']
book=Workbook();book.active['A1']='=1+1';b=io.BytesIO();book.save(b)
def rewrite(data, mode):
    out=io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(data)) as source,zipfile.ZipFile(out,'w') as target:
        for item in source.infolist():
            raw=source.read(item.filename)
            if item.filename=='xl/worksheets/sheet1.xml':
                doc=minidom.parseString(raw);cell=doc.getElementsByTagName('c')[0]
                values=[child for child in cell.childNodes if child.nodeType==child.ELEMENT_NODE and child.localName=='v']
                for child in values:cell.removeChild(child)
                if mode=='cached':
                    value=doc.createElementNS(cell.namespaceURI,'v');value.appendChild(doc.createTextNode('2'));cell.appendChild(value)
                raw=doc.toxml(encoding='UTF-8')
            target.writestr(item,raw)
    return out.getvalue()
cached=rewrite(b.getvalue(),'cached');cleared=rewrite(cached,'cleared');restored=rewrite(cleared,'cached')
assert load_workbook(io.BytesIO(cached),data_only=True).active['A1'].value==2
assert load_workbook(io.BytesIO(cleared),data_only=True).active['A1'].value is None
assert load_workbook(io.BytesIO(restored),data_only=True).active['A1'].value==2
print('minidom validates five alignments and preserves five inverse before-images; openpyxl reads cached, cleared, restored values')
