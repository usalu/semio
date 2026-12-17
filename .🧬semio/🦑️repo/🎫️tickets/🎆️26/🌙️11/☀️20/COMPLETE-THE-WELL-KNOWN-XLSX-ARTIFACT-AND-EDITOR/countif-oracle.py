import json, pathlib, subprocess, sys
import openpyxl
root = pathlib.Path(__file__).parent
fixture = pathlib.Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/🔎️countif.json')
fixtures = (fixture.with_name(sys.argv[1]),) if len(sys.argv) > 1 else (fixture, fixture.with_name('🔎️countifs.json'))
work = root / '🗑️generated' / ('conditional-count-oracle' + ('-' + pathlib.Path(sys.argv[1]).name if len(sys.argv) > 1 else ''))
in_dir, out_dir = (work / name for name in ('in', 'out'))
in_dir.mkdir(parents=True, exist_ok=True)
out_dir.mkdir(parents=True, exist_ok=True)

def verify(book, case, expected):
    """🧪 Compare every authored expected cache against LibreOffice."""
    source = in_dir / (case + '.xlsx')
    book.save(source)
    subprocess.run(['soffice', '-env:UserInstallation=' + (work / 'profile').resolve().as_uri(), '--headless', '--convert-to', 'xlsx', '--outdir', str(out_dir), str(source)], check=True, stdout=subprocess.DEVNULL)
    actual = openpyxl.load_workbook(out_dir / source.name, data_only=True)
    for address, expected_value in expected.items():
        name, ref = address.rsplit('!', 1)
        value = actual[name][ref].value
        want = expected_value['error'] if isinstance(expected_value, dict) else expected_value
        if value != want: sys.exit(f'{case} {address}: {value!r} != {want!r}')

for case in (case for path in fixtures for case in json.loads(path.read_text())['cases']):
    book = openpyxl.Workbook()
    book.remove(book.active)
    for sheet in case['sheets']:
        ws = book.create_sheet(sheet['name'])
        for ref, value in sheet['cells'].items(): ws[ref] = value
    verify(book, case['id'], case['expected'])
print('LibreOffice matches all conditional calculation vectors')
