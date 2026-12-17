import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
source = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️numeric-batch/🧪️tests/journal.json'
data = json.loads(source.read_text())
db = sqlite3.connect(':memory:')
db.execute('create table cell(position integer primary key, original text, replacement text, current text)')
db.executemany('insert into cell values (?, ?, ?, ?)', ((i, old, new, old) for i, (old, new) in enumerate(zip(data['original'], data['replacement']))))
cursor = 0
for turn in data['turns']:
    if turn['event'] == 'apply':
        db.execute('update cell set current = replacement where position = ?', (cursor,))
        cursor += 1
    elif turn['event'] == 'cancel':
        cursor -= 1
        db.execute('update cell set current = original where position = ?', (cursor,))
    assert cursor == turn['cursor']
    assert [row[0] for row in db.execute('select current from cell order by position')] == turn['post']
print(f"SQLite batch journal oracle: {2 * len(data['turns'])} assertions passed")
receipts = json.loads(source.with_name('receipts.json').read_text())
for case in receipts['cases']:
    actual = db.execute('select ? = ? and ? and ? and ? = ?', (case['proof'], receipts['action'], case['accepted'], case['published'], case.get('postProof'), receipts['publication'])).fetchone()[0]
    assert bool(actual) == case['release'], case['name']
print(f"SQLite publication receipt oracle: {len(receipts['cases'])} assertions passed")
lexemes = json.loads(source.with_name('lexeme.json').read_text())
for case in lexemes['cases']:
    actual = db.execute('select ? = ? collate binary', (case['mutation'], case['diff'])).fetchone()[0]
    assert bool(actual) == case['match']
print(f"SQLite authored lexeme oracle: {len(lexemes['cases'])} assertions passed")
coordinates = json.loads(source.with_name('coordinate.json').read_text())
db.execute('create table physical_cell(ordinal integer, row integer, col integer, path text)')
import re
import xml.etree.ElementTree as ET
sheet = ET.fromstring(coordinates['worksheetXml'])[0]
selected = {case['row'] for case in coordinates['cases']}
ordinal = 0
previous_row = 0
for row_index, row in enumerate(sheet):
    previous_row = int(row.get('r', previous_row + 1))
    if previous_row not in selected:
        continue
    previous_col = -1
    for cell_index, cell in enumerate(row):
        ref = cell.get('r')
        if ref is None:
            previous_col += 1
        else:
            match = re.fullmatch(r'([A-Z]+)([1-9][0-9]*)', ref)
            assert match and int(match.group(2)) == previous_row
            previous_col = 0
            for char in match.group(1):
                previous_col = previous_col * 26 + ord(char) - ord('A') + 1
            previous_col -= 1
        db.execute('insert into physical_cell values (?, ?, ?, ?)', (ordinal, previous_row, previous_col, json.dumps([0, row_index, cell_index])))
        ordinal += 1
for case in coordinates['cases']:
    row = db.execute('select path from physical_cell where row = ? and col = ? order by ordinal limit 1', (case['row'], case['column'])).fetchone()
    assert (json.loads(row[0]) if row else None) == case['expected']
print(f"SQLite first-physical-coordinate oracle: {len(coordinates['cases'])} assertions passed")
malformed = coordinates['malformedSelection']
bad_row = next(row for row in sheet if row.get('r') == str(malformed['row']))
assert any(not re.fullmatch(r'([A-Z]+)([1-9][0-9]*)', cell.get('r', '')) for cell in bad_row) == malformed['refused']
original = dict(root='worksheet-sheet', authority='authority-sheet', mutation='original-authored', snapshot='original-workbook')
db.execute('create table original_binding(root text, authority text, mutation text, snapshot text)')
db.execute('insert into original_binding values (?, ?, ?, ?)', tuple(original.values()))
for case in coordinates['bindingCases']:
    observed = original.copy()
    if case['difference'] is not None:
        observed[case['difference']] = 'foreign'
    found = db.execute('select 1 from original_binding where root=:root and authority=:authority and mutation=:mutation and snapshot=:snapshot', observed).fetchone()
    assert bool(found) == case['admitted'], case['difference']
print(f"SQLite original worksheet coordinate binding oracle: {len(coordinates['bindingCases']) + 1} assertions passed")
db.execute('create table batch_coordinate(coords integer, row integer, col integer)')
for case in coordinates['batches']:
    db.execute('delete from batch_coordinate')
    db.executemany('insert into batch_coordinate values (?, ?, ?)', ((i, *pair) for i, pair in enumerate(case['coordinates'])))
    unordered = db.execute('''
        select 1 from batch_coordinate current join batch_coordinate prior on prior.coords = current.coords - 1
        where (prior.row, prior.col) >= (current.row, current.col)
    ''').fetchone()
    if unordered:
        matches, status = [], 'refused'
    else:
        matches = [[idx, json.loads(path)] for idx, path in db.execute('''
            select coord.coords, cell.path from batch_coordinate coord
            join physical_cell cell on cell.ordinal = (
                select min(physical_cell.ordinal) from physical_cell
                where physical_cell.row = coord.row and physical_cell.col = coord.col
            )
            order by cell.ordinal
        ''')]
        malformed_selected = db.execute('select 1 from batch_coordinate where row = ?', (malformed['row'],)).fetchone()
        status = 'refused' if malformed_selected else 'complete' if len(matches) == len(case['coordinates']) else 'missing'
    assert matches == case['matches'] and status == case['status'], case
print(f"SQLite single-pass coordinate batch oracle: {len(coordinates['batches'])} assertions passed")
addresses = json.loads((source.parent.parent / '🎯️semantic/🧪️tests/worksheet-address.json').read_text())
base = addresses['base']
for case in addresses['cases']:
    actual = base | case['changes']
    expected = db.execute('select ? = ? and ? = ? and ? = ? and ? = ? and ? = ?', (base['partPath'], actual['partPath'], json.dumps(base['nodePath']), json.dumps(actual['nodePath']), base['namespaceUri'], actual['namespaceUri'], base['localName'], actual['localName'], base['revision'], actual['revision'])).fetchone()[0]
    assert bool(expected) == case['equal'], case['name']
print(f"SQLite worksheet address oracle: {len(addresses['cases'])} assertions passed")
