from pathlib import Path
from zipfile import ZipFile
from xml.etree import ElementTree as E
import json

root=Path.cwd()
d=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format'
fixture=json.loads((d/'🔣️.json').read_text())
ns={'x':'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
with ZipFile(d/'openpyxl.xlsx') as z:
    workbook=E.fromstring(z.read('xl/workbook.xml'))
    styles=E.fromstring(z.read('xl/styles.xml'))
    sheet=E.fromstring(z.read('xl/worksheets/sheet1.xml'))
    assert workbook.find('x:sheets/x:sheet',ns).get('name') == fixture['sheet'] == 'Sheet'
    cell=sheet.find('x:sheetData/x:row/x:c',ns)
    assert cell.get('r')=='A1' and int(cell.get('s'))==fixture['styleIndex']==1
    assert float(cell.find('x:v',ns).text)==fixture['numericValue']==0.125
    xf=styles.find('x:cellXfs',ns)[1]
    assert int(xf.get('numFmtId'))==fixture['formatId']==164 and int(xf.get('xfId'))==0 and xf.get('applyNumberFormat') is None
    fmt=styles.find('x:numFmts/x:numFmt',ns)
    assert int(fmt.get('numFmtId'))==164 and fmt.get('formatCode')==fixture['formatCode']=='0.0% \"source\"'
case=json.loads((d/'📊️cell-presentation.json').read_text())
xml=E.fromstring(case['cacheWorksheet'])
rows=xml.findall('x:sheetData/x:row/x:c',ns)
assert [row.find('x:v',ns) is not None for row in rows] == case['cached'] == [True,True,False]
assert all(row.find('x:f',ns).text == '\"\"' for row in rows)
for filename,key,count in [('📊️display.json','cases',17),('🕰️time-display.json','cells',12),('📅️date-display.json','cells',16)]:
    assert len(json.loads((d/filename).read_text())[key])==count
print('xlsx ZIP/XML, empty-cache distinctions and display inventories verified')
