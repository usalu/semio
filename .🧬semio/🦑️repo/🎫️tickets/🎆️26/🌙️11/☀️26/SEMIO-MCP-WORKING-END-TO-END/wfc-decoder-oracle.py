import json, re, sqlite3
from pathlib import Path
here = Path(__file__).resolve().parent
folder = here / 'wfc-decoder'
manifest = (folder / 'Cargo.toml').read_text()
paths = re.findall(r'path = "([^"]+)"', manifest)
assert len(paths) == 6
for path in paths[1:]:
    assert (folder / path / 'Cargo.toml').is_file(), path
rows = json.loads((folder / 'identity-cases.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table allowed(schema text, kind text, standard text, subset text)')
db.execute('insert into allowed values (?,?,?,?)', ('s.wfc.bitmap','s.wfc.bitmap','1','*'))
for row in rows:
    dialect = row['dialect'] or [None, None, None]
    actual = db.execute('select exists(select 1 from allowed where schema=? and kind=? and standard=? and subset=?)', (row['schema'], *dialect)).fetchone()[0]
    assert bool(actual) == row['accepted'], row
print(f'SQLite: {len(rows)} exact identity cases and dependency paths passed')
