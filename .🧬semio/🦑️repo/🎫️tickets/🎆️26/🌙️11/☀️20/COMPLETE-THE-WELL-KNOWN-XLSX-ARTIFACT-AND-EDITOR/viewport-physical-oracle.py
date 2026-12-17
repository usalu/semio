import json
import pathlib
import sqlite3

root = pathlib.Path(__file__).resolve().parents[7]
fixture_path = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🪟️viewport-index/🧪️tests/physical.json'
fixture = json.loads(fixture_path.read_text())
db = sqlite3.connect(':memory:')
db.execute('create table physical(row integer, col integer, row_index integer, cell_index integer)')
previous_row = 0
for row_index, row in enumerate(fixture['rows']):
    row_number = row.get('r', previous_row + 1)
    previous_row = row_number
    previous_col = 0
    for cell_index, cell in enumerate(row['cells']):
        reference = cell.get('r')
        col = ord(reference[0]) - ord('A') + 1 if reference else previous_col + 1
        if reference:
            assert int(reference[1:]) == row_number
        previous_col = col
        db.execute('insert into physical values (?,?,?,?)', (row_number, col, row_index, cell_index))
query = '''with ranked as (select *, row_number() over (partition by row, col order by row_index, cell_index) as occurrence from physical) select row,col,row_index,cell_index from ranked where occurrence=1 order by row,col'''
actual = db.execute(query).fetchall()
expected = [(entry['row'], entry['col'], *entry['path'][1:]) for entry in fixture['firstPhysical']]
assert actual == expected, (actual, expected)
for window in fixture['windows']:
    selected = [[row, col] for row, col, _, _ in actual if window['rows'][0] <= row <= window['rows'][1] and window['cols'][0] <= col <= window['cols'][1]]
    assert selected == window['expected'], (selected, window['expected'])
print(f"SQLite: {len(actual)} first-physical cells and {len(fixture['windows'])} windows passed")
