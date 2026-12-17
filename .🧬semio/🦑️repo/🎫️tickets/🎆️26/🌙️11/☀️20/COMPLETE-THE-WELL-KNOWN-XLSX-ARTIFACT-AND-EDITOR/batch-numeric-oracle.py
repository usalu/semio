import json
import sqlite3
import xml.etree.ElementTree as ET
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🔢️set-numeric-cells/🧪️tests/cases.json'
data = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
db.execute('create table physical(sequence integer, row integer, col integer, value text, path text)')
ns = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'
root_element = ET.fromstring(data['worksheetXml'])
rows = root_element.find(f'{ns}sheetData')
data_index = list(root_element).index(rows)
last_row = 0
sequence = 0
for row_index, row in enumerate(rows):
    last_row = int(row.get('r', last_row + 1))
    last_col = -1
    for cell_index, cell in enumerate(row):
        ref = cell.get('r')
        if ref:
            letters = ''.join(c for c in ref if c.isalpha())
            last_col = 0
            for char in letters:
                last_col = last_col * 26 + ord(char.upper()) - ord('A') + 1
            last_col -= 1
        else:
            last_col += 1
        value = cell.find(f'{ns}v')
        if value is not None:
            path = [data_index, row_index, cell_index, list(cell).index(value), 0]
            db.execute('insert into physical values (?, ?, ?, ?, ?)', (sequence, last_row, last_col, value.text, json.dumps(path)))
        sequence += 1
db.execute('create table changed(sequence integer)')
for item, expected in zip(data['cells'], data['oldLexemes']):
    actual = db.execute('select value from physical where row = ? and col = ? order by sequence limit 1', (item['row'], item['column'])).fetchone()
    assert actual == (expected,)
    db.execute('insert into changed select sequence from (select sequence, value from physical where row = ? and col = ? order by sequence limit 1) where value != ?', (item['row'], item['column'], item['lexeme']))
    db.execute('update physical set value = ? where sequence = (select min(sequence) from physical where row = ? and col = ?)', (item['lexeme'], item['row'], item['column']))
for item, expected in zip(data['cells'], data['expectedLexemes']):
    assert db.execute('select value from physical where row = ? and col = ? order by sequence limit 1', (item['row'], item['column'])).fetchone() == (expected,)
assert db.execute('select value from physical where row = 2 and col = 1 order by sequence desc limit 1').fetchone() == (data['untouchedDuplicate'],)
assert [json.loads(row[0]) for row in db.execute('select path from changed join physical using(sequence) order by sequence')] == data['physicalPaths']
print('SQLite numeric-batch oracle: 8 assertions passed')
