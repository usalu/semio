from pathlib import Path
from subprocess import run
from zipfile import ZipFile
import csv
import json
import sys
import xml.etree.ElementTree as ET

root = Path.cwd()
base = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base'
cases = json.loads((base / '👁️viewer/🧪️tests/🔬️unit' / (sys.argv[1] if len(sys.argv) > 1 else 'custom-numbers.json')).read_text())
source = base / '🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx'
generated = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/🗑️generated/viewer-custom-oracle'
generated.mkdir(parents=True, exist_ok=True)
namespace = {'s': 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
for index, case in enumerate(cases):
    workbook = generated / f'case-{index}.xlsx'
    with ZipFile(source) as src, ZipFile(workbook, 'w') as dst:
        for item in src.infolist():
            data = src.read(item.filename)
            if item.filename == 'xl/styles.xml':
                xml = ET.fromstring(data)
                xml.find('s:numFmts/s:numFmt', namespace).set('formatCode', case['code'])
                data = ET.tostring(xml)
            elif item.filename == 'xl/worksheets/sheet1.xml':
                xml = ET.fromstring(data)
                cell = xml.find('.//s:c', namespace)
                cell.find('s:v', namespace).text = str(case['value'])
                if 'rowStyle' in case or 'columnStyle' in case:
                    cell.attrib.pop('s', None)
                    if 'explicitStyle' in case:
                        cell.set('s', str(case['explicitStyle']))
                    if case.get('rowStyle'):
                        row = xml.find('.//s:row', namespace)
                        row.set('s', str(case.get('rowIndex', 1)))
                        row.set('customFormat', '1' if case.get('rowCustom', True) else '0')
                    if case.get('columnStyle'):
                        uri = namespace['s']
                        columns = ET.Element(f'{{{uri}}}cols')
                        ET.SubElement(columns, f'{{{uri}}}col', min='1', max='1', style='1')
                        xml.insert(list(xml).index(xml.find('s:sheetData', namespace)), columns)
                data = ET.tostring(xml)
            elif item.filename == 'xl/workbook.xml' and 'date1904' in case:
                xml = ET.fromstring(data)
                xml.find('s:workbookPr', namespace).set('date1904', '1' if case['date1904'] else '0')
                data = ET.tostring(xml)
            dst.writestr(item, data)
    profile = (generated / 'profile').as_uri()
    run(['soffice', '--headless', f'-env:UserInstallation={profile}', '--convert-to', 'csv:Text - txt - csv (StarCalc):44,34,76,1,,1033,false,true,true', '--outdir', str(generated), str(workbook)], check=True, capture_output=True)
    with (generated / f'case-{index}.csv').open(newline='') as output:
        actual = next(csv.reader(output))[0]
    assert actual == case.get('en', case.get('expected')), (case, actual)
print(f'LibreOffice verified {len(cases)} custom-format cases')
