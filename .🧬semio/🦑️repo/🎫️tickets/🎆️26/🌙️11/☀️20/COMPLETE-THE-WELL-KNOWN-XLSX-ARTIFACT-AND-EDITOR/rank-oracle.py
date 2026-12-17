import json, pathlib, subprocess, sys
import openpyxl
root = pathlib.Path(__file__).parent
fixture = pathlib.Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️rank.json')
data = json.loads(fixture.read_text())
in_dir, out_dir = (root / '🗑️generated' / name for name in ('rank-in', 'rank-out'))
in_dir.mkdir(parents=True, exist_ok=True)
out_dir.mkdir(parents=True, exist_ok=True)

def verify(book, case, expected):
    """🧪 Compare every authored expected cache against LibreOffice."""
    source = in_dir / (case + '.xlsx')
    book.save(source)
    subprocess.run(['soffice', '-env:UserInstallation=' + (root / '🗑️generated' / 'rank-profile').resolve().as_uri(), '--headless', '--convert-to', 'xlsx', '--outdir', str(out_dir), str(source)], check=True, stdout=subprocess.DEVNULL)
    actual = openpyxl.load_workbook(out_dir / source.name, data_only=True)
    for address, expected_value in expected.items():
        name, ref = address.rsplit('!', 1)
        value = actual[name][ref].value
        want = expected_value['error'] if isinstance(expected_value, dict) else expected_value
        if value != want: sys.exit(f'{case} {address}: {value!r} != {want!r}')

if '--cache-setup' in sys.argv[1:]:
    archive = fixture.parent.parent / '🧮️formula-cache'
    workbook = openpyxl.load_workbook(archive / '📊️workbook.xlsx')
    expected = json.loads((archive / '🔣️.json').read_text())
    for ref, formula in expected['rank_setup'].items():
        workbook['Data'][ref] = formula
    verify(workbook, 'rank-cache-setup', {f'Data!{ref}': value for ref, value in expected['rank_initial'].items()})
    print('LibreOffice matches the initial rank caches')
    sys.exit(0)

for case in data['cases']:
    book = openpyxl.Workbook()
    book.remove(book.active)
    for sheet in case['sheets']:
        ws = book.create_sheet(sheet['name'])
        for ref, value in sheet['cells'].items(): ws[ref] = value
    verify(book, case['id'], case['expected'])
print('LibreOffice matches all rank vectors')
