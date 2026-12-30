"""Check ticket viewport cases against openpyxl, lxml and JSON Schema."""
from io import BytesIO
import json
from pathlib import Path
from zipfile import ZipFile
from lxml import etree
from jsonschema import Draft202012Validator
from openpyxl import Workbook, load_workbook
from openpyxl.utils.cell import get_column_letter, range_boundaries
from openpyxl.workbook.defined_name import DefinedName

root = Path(__file__).parent
data = json.loads((root / 'defined-name-viewport-cases.json').read_text())
schema = json.loads((root / 'defined-name-viewport-cases.schema.json').read_text())
Draft202012Validator.check_schema(schema)
Draft202012Validator(schema).validate(data)
book = Workbook()
book.active.title = data['sheets'][0]['name']
for sheet in data['sheets'][1:]: book.create_sheet(sheet['name'])
for sheet in data['sheets']: book[sheet['name']].sheet_state = 'hidden' if sheet['hidden'] else 'visible'
for item in data['names']:
    owner = book.defined_names if item['scope'] == 'workbook' else book[item['scope']].defined_names
    owner.add(DefinedName(item['name'], attr_text=item['expression']))
buffer = BytesIO()
book.save(buffer)
raw = buffer.getvalue()
book = load_workbook(BytesIO(raw))
with ZipFile(BytesIO(raw)) as archive:
    xml = etree.fromstring(archive.read('xl/workbook.xml'))
    authored = xml.xpath("//*[local-name()='definedName']")
    assert len(authored) == len(data['names'])
for case in data['cases']:
    owner = book.defined_names if case['scope'] == 'workbook' else book[case['scope']].defined_names
    name = owner[case['name']]
    targets = list(name.destinations)
    assert len(targets) == 1, case['label']
    target, area = targets[0]
    left, top, right, bottom = range_boundaries(area)
    bounds = [top, left - 1, bottom, right - 1]
    accepted = (case['origin'] == case['grid'] and case['capturedRevision'] == case['liveRevision'] and
                case['pin'] == case['sheet'] == target and book[target].sheet_state == 'visible' and
                (case['scope'] == 'workbook' or case['scope'] == case['sheet']) and
                case['mode'] == 'multiple' and not case['hiddenAxis'] and not case['merged'] and
                (bottom-top+1)*(right-left+1) <= data['maxSelectedCells'])
    assert accepted == (case['expect'] == 'select'), case['label']
    if accepted:
        assert bounds == case['bounds'], case['label']
        ids = [f"rId1!{get_column_letter(column)}{row}" for row in range(top,bottom+1) for column in range(left,right+1)]
        assert len(ids) == len(set(ids)) == (bottom-top+1)*(right-left+1)
        window, table, scope = case['grid'], 'xlsx-sheet-rId1-grid', ids[0]
        pick = f"table-cell:{top-1}:{left-1}:{len(window.encode())}:{len(table.encode())}:{window}{table}{scope}"
        assert pick.endswith(scope) and len(ids) <= data['maxSelectedCells']
print(f"validated {len(data['cases'])} viewport cases; {sum(case['expect']=='select' for case in data['cases'])} select")
