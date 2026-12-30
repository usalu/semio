import io, json, pathlib, sqlite3, sys, uuid, zipfile
root = pathlib.Path(sys.argv[1])
fixture = root / '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-issues/🧫️fixtures/foreign.bcf'
output = io.BytesIO()
with zipfile.ZipFile(fixture) as original, zipfile.ZipFile(output, 'w') as changed:
    for info in original.infolist():
        data = original.read(info.filename)
        if info.filename.endswith('markup.bcf'):
            data = data.replace(b'187ba7ec-5499-5bfe-bb7c-25aeb5b5d21c\x22', b'187BA7EC-5499-5BFE-BB7C-25AEB5B5D21C\x22').replace(b'94897030-e638-52f7-8e8b-333e3d2777fa\x22', b'94897030-E638-52F7-8E8B-333E3D2777FA\x22')
        changed.writestr(info, data)
with zipfile.ZipFile(output) as changed:
    xml = next(changed.read(n) for n in changed.namelist() if n.endswith('markup.bcf'))
    assert b'187BA7EC-5499-5BFE-BB7C-25AEB5B5D21C' in xml
    assert b'94897030-E638-52F7-8E8B-333E3D2777FA' in xml
db = sqlite3.connect(':memory:')
for row in json.loads(pathlib.Path(__file__).with_name('bim-bcf-case-vectors.json').read_text()):
    assert (uuid.UUID(row['existing']) == uuid.UUID(row['incoming'])) == row['same']
    assert bool(db.execute('select ? = ? collate nocase', (row['existing'], row['incoming'])).fetchone()[0]) == row['same']
print('in-memory ZIP fixture and UUID/SQLite identity oracle passed')
