import json
from pathlib import Path, PurePosixPath, PureWindowsPath

root = Path.cwd()
fixture = root / '🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🧫️fixtures/dependencies-state.json'
rows = json.loads(fixture.read_text())['cases']
for row in rows:
    path = PureWindowsPath if row['platform'] == 'win32' else PurePosixPath
    checkout, state = path(row['root']), path(row['dependencies'])
    if not state.is_absolute():
        actual = None
    elif checkout == state or state in checkout.parents or state == checkout / '.cache':
        actual = str(checkout.joinpath(*row['segments']))
    elif row['segments'][:3] == ['.cache', 'b', 'd']:
        actual = str(state.joinpath(*row['segments'][1:]))
    else:
        actual = str(checkout.joinpath(*row['segments']))
    assert actual == row['expected'], (row['name'], actual, row['expected'])
    print(row['name'], 'PASS')
