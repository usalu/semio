"""Independently author and inspect ISO-date worksheet cells in both workbook epochs."""
from datetime import date, datetime
from json import loads
from pathlib import Path
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import Workbook, load_workbook
from openpyxl.utils.datetime import CALENDAR_MAC_1904
here=Path(__file__).resolve().parent
root=here.parents[6]
fixture=loads((here/'iso-date-audit.json').read_text())
for epoch in fixture['epochs']:
    workbook=Workbook(iso_dates=True)
    if epoch=='1904': workbook.epoch=CALENDAR_MAC_1904
    sheet=workbook.active
    sheet['A1']=date.fromisoformat(fixture['cells'][0]['iso'])
    sheet['B1']=datetime.fromisoformat(fixture['cells'][1]['iso'])
    for item in fixture['cells']: sheet[item['address']].number_format=item['numberFormat']
    target=here/'🗑️generated'/f'iso-date-audit-{epoch}.xlsx';workbook.save(target)
    reloaded=load_workbook(target)
    for item in fixture['cells']:
        cell=reloaded.active[item['address']]
        assert cell.value.isoformat().startswith(item['iso']) and cell.number_format==item['numberFormat']
    with ZipFile(target) as package: xml=ET.fromstring(package.read('xl/worksheets/sheet1.xml'))
    ns={'s':'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
    for item in fixture['cells']:
        cell=xml.find(f".//s:c[@r='{item['address']}']",ns)
        assert cell.get('t')=='d' and cell.find('s:v',ns).text==item['iso'] and cell.get('s') is not None
workbook_source=(root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook/🦀️.rs').read_text()
presentation=(root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/cell-value.rs').read_text()
start=workbook_source.index('fn extract_typed_value');end=workbook_source.index('\n}',start)
projection=workbook_source[start:end]
assert 'Some("d")' not in projection and 'Some(_) => Ok(XlsxCellValue::InlineString(value()?.unwrap_or_default().into_owned()))' in projection
assert 'XlsxCellValue::InlineString(text) | XlsxCellValue::Error(text) => text.clone()' in presentation
print('openpyxl ISO dates and number formats verified; live projection source treats t=d as text')
