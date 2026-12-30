import json
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile, ZIP_DEFLATED
from lxml import etree
from openpyxl import Workbook,load_workbook
from openpyxl.utils.datetime import WINDOWS_EPOCH,MAC_EPOCH,from_ISO8601,to_excel
law=json.loads(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧪️tests/🔬️unit/iso-date.json').read_text())
ns='http://schemas.openxmlformats.org/spreadsheetml/2006/main'
for epoch,key in [(WINDOWS_EPOCH,'serial1900'),(MAC_EPOCH,'serial1904')]:
 book=Workbook();book.epoch=epoch;book.iso_dates=True
 book.active['A1']=from_ISO8601(law['date'])
 book.active['A2']='=NOW()'
 original=BytesIO();book.save(original);original.seek(0)
 output=BytesIO()
 with ZipFile(original) as src, ZipFile(output,'w',ZIP_DEFLATED) as dst:
  for item in src.infolist():
   data=src.read(item.filename)
   if item.filename=='xl/worksheets/sheet1.xml':
    root=etree.fromstring(data);cell=root.xpath('.//s:c[@r="A2"]',namespaces={'s':ns})[0];cell.set('t','d');cell.find('{%s}v'%ns).text=law['datetime'];data=etree.tostring(root,encoding='utf-8')
   dst.writestr(item,data)
 output.seek(0);read=load_workbook(output,data_only=True)
 assert read.epoch==epoch
 assert read.active['A1'].value==from_ISO8601(law['date'])
 assert read.active['A2'].value==from_ISO8601(law['datetime'])
 assert to_excel(read.active['A1'].value,epoch)==law[key]
 output.seek(0);formula=load_workbook(output,data_only=False)
 assert formula.active['A2'].value=='=NOW()'
 output.seek(0)
 with ZipFile(output) as package:
  root=etree.fromstring(package.read('xl/worksheets/sheet1.xml'));cell=root.xpath('.//s:c[@r="A2"]',namespaces={'s':ns})[0]
  assert cell.get('t')=='d' and cell.find('{%s}v'%ns).text==law['datetime']
print('openpyxl read authored ISO date and formula cache in both workbook epochs')
