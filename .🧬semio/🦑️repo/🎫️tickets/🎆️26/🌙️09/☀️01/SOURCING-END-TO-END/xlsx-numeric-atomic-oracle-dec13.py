from pathlib import Path
from io import BytesIO
import json, sqlite3, sys

ticket = Path(__file__).resolve().parent
sys.path.insert(0, str(ticket / '🗑️generated/xlsx-oracle-deps'))
import openpyxl

data = json.loads((ticket / 'xlsx-numeric-atomic-cases-dec13.json').read_text())
assert openpyxl.__version__ == '3.1.5'
for case in data['cases']:
    db = sqlite3.connect(':memory:', isolation_level=None)
    db.execute('CREATE TABLE cells (row INTEGER NOT NULL, col INTEGER NOT NULL, lexeme TEXT NOT NULL, PRIMARY KEY(row, col))')
    db.executemany('INSERT INTO cells VALUES (?, ?, ?)', [(x['row'],x['column'],x['lexeme']) for x in data['original']])
    db.execute('BEGIN')
    accepted = True
    try:
        if case['worksheet'] != data['worksheet']:
            raise ValueError('worksheet identity')
        for cell in case['cells']:
            row, col = cell['row'], cell['column']
            if not (1 <= row <= 1048576 and 0 <= col <= 16383):
                raise ValueError('coordinate')
            cursor = db.execute('UPDATE cells SET lexeme=? WHERE row=? AND col=?', (cell['lexeme'], row, col))
            if cursor.rowcount != 1:
                raise ValueError('target absent')
        db.execute('COMMIT')
    except ValueError:
        db.execute('ROLLBACK')
        accepted = False
    actual = [dict(row=row, column=column, lexeme=lexeme) for row,column,lexeme in db.execute('SELECT row,col,lexeme FROM cells ORDER BY row,col')]
    assert actual == case['after']
    assert ('applied' if accepted else 'rejected') == case['result']
    book = openpyxl.Workbook()
    sheet = book.active
    for cell in actual:
        sheet.cell(cell['row'], cell['column']+1, float(cell['lexeme']))
    stream = BytesIO()
    book.save(stream)
    stream.seek(0)
    reopened = openpyxl.load_workbook(stream, data_only=True).active
    assert [(reopened.cell(cell['row'],cell['column']+1).value) for cell in actual] == [float(cell['lexeme']) for cell in actual]
    db.close()
print(f"SQLite atomicity and openpyxl workbook oracle: {len(data['cases'])} design cases pass")
