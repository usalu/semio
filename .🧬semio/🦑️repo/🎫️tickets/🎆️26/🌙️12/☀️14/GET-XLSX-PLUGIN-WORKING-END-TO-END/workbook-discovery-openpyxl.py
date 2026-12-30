from pathlib import Path
from io import BytesIO
from posixpath import normpath
from zipfile import ZipFile
from lxml import etree
import openpyxl
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/🔬️discovery/sheets.tsv')
rows=[line.split('\t') for line in p.read_text().splitlines()]
book=openpyxl.Workbook();book.active.title=rows[0][1]
for _,name,_ in rows[1:]:book.create_sheet(name)
buf=BytesIO();book.save(buf)
with ZipFile(buf) as z:
 rels=etree.fromstring(z.read('_rels/.rels')); relns={'p':'http://schemas.openxmlformats.org/package/2006/relationships'}
 rel=rels.xpath('./p:Relationship[@Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"]',namespaces=relns)
 assert len(rel)==1
 path=normpath(rel[0].get('Target').lstrip('/')); assert path=='xl/workbook.xml'
 root=etree.fromstring(z.read(path));ns={'s':'http://schemas.openxmlformats.org/spreadsheetml/2006/main','r':'http://schemas.openxmlformats.org/officeDocument/2006/relationships'}
 sheets=root.xpath('./s:sheets/s:sheet',namespaces=ns)
 assert [node.get('name') for node in sheets]==[row[1] for row in rows]
 assert [node.get('{%s}id'%ns['r']) for node in sheets]==[row[2] for row in rows]
print('openpyxl and lxml matched normalized workbook path, sheet order and relationship IDs')
