from pathlib import Path
import csv
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection/🧾️report/method2-level1.tsv'
db = sqlite3.connect(':memory:')
db.execute('create table evidence (method text, agreement text, visit text, parameters text, efficiency text, reference text, expected text)')
with fixture.open() as stream:
    rows = list(csv.reader(stream, delimiter='\t'))[1:]
db.executemany('insert into evidence values (?,?,?,?,?,?,?)', rows)
actual = db.execute("select method='method2' and agreement='agreed' and visit='completed' and length(trim(parameters))>0 and length(trim(efficiency))>0 and length(trim(reference))>0, expected from evidence").fetchall()
assert actual and all(bool(value) == (expected == 'true') for value, expected in actual)
print(f'{len(actual)} Method 2 level 1 rows agree with SQLite')
