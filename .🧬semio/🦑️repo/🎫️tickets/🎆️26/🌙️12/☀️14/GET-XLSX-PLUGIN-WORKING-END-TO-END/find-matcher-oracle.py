from pathlib import Path
import json
import openpyxl

base = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🔎️find/🧪️tests/🧫️fixtures')
cases = json.loads((base / 'matches.json').read_text())
sheet = openpyxl.Workbook().active
for row, case in enumerate(cases, 1):
    sheet.cell(row, 1, ''.join(case['parts']))
    query = case['query']
    text = sheet.cell(row, 1).value
    if not case['matchCase']:
        query, text = query.lower(), text.lower()
    actual = text == query if case['wholeCell'] else query in text
    assert actual == case['expected'], (case, actual)
print(f'openpyxl verified {len(cases)} search cases')
viewer = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/picture.xlsx')
sheet = openpyxl.load_workbook(viewer, data_only=True)['Data']
cases = json.loads((base / 'sheet-find.json').read_text())
for case in cases:
    hits = [(cell.row, cell.column - 1) for row in sheet for cell in row if cell.value is not None and case['query'].lower() in str(cell.value).lower()]
    start = tuple(case['start']) if case['start'] else None
    after = [hit for hit in hits if start is None or hit > start]
    selected = min(after or hits, default=None)
    expected = None if case['row'] is None else (case['row'], case['column'])
    assert selected == expected, (case, selected)
print(f'openpyxl verified {len(cases)} sheet searches')
