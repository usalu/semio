from pathlib import Path
from lxml import etree
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/🔬️discovery/sheets.tsv')
rows=[(int(i),name,id) for i,name,id in (line.split('\t') for line in p.read_text().splitlines())]
rel='http://schemas.openxmlformats.org/officeDocument/2006/relationships'
for ns in ['http://schemas.openxmlformats.org/spreadsheetml/2006/main','http://purl.oclc.org/ooxml/spreadsheetml/main']:
 root=etree.Element('{%s}workbook'%ns,nsmap={None:ns,'r':rel}); sheets=etree.SubElement(root,'{%s}sheets'%ns)
 for i,name,id in rows:
  while len(sheets)<i: etree.SubElement(sheets,'{%s}other'%ns)
  node=etree.SubElement(sheets,'{%s}sheet'%ns,name=name);node.set('{%s}id'%rel,id)
 actual=[(sheets.index(node),node.get('name'),node.get('{%s}id'%rel)) for node in root.xpath('./s:sheets/s:sheet',namespaces={'s':ns})]
 assert actual==rows
print('lxml matched original workbook entry positions, names and relationship IDs in both dialects')
