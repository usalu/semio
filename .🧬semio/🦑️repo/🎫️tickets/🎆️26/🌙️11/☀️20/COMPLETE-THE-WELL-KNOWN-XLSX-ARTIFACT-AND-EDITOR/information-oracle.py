import json, pathlib, subprocess, sys
import openpyxl
from openpyxl.worksheet.formula import ArrayFormula
root = pathlib.Path(__file__).parent
fixture = pathlib.Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️information.json')
fixture = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else fixture
data = json.loads(fixture.read_text())
if 'beforeResult' in data:
    dependency = data
    def dependency_case(name, cells, values):
        array = {'range': dependency['array'], 'formula': '=' + dependency['formula'], 'expected': values}
        return {'id': name, 'sheets': [{'name': dependency['sheet'], 'cells': cells, 'arrays': [array]}], 'expected': {}}
    cases = [dependency_case('array-before', dependency['before'], dependency['beforeResult'])]
    for variant in dependency['cases']:
        cells = dependency['before'].copy()
        if variant['value'] is None:
            cells.pop(variant['address'])
        else:
            cells[variant['address']] = variant['value']
        assert (variant['result'] != dependency['beforeResult']) == variant['affected']
        cases.append(dependency_case(variant['id'], cells, variant['result']))
    data = {'cases': cases}
in_dir, out_dir = (root / '🗑️generated' / name for name in ('information-in', 'information-out'))
in_dir.mkdir(parents=True, exist_ok=True)
out_dir.mkdir(parents=True, exist_ok=True)
for case in data['cases']:
    book = openpyxl.Workbook()
    book.remove(book.active)
    for sheet in case['sheets']:
        ws = book.create_sheet(sheet['name'])
        for ref, value in sheet['cells'].items(): ws[ref] = value
        for array in sheet.get('arrays', []):
            anchor = array['range'].split(':')[0]
            ws[anchor] = ArrayFormula(array['range'], array['formula'])
    source = in_dir / (case['id'] + '.xlsx')
    book.save(source)
    target = out_dir / source.name
    target.unlink(missing_ok=True)
    subprocess.run(['soffice', '-env:UserInstallation=' + (root / '🗑️generated' / 'information-profile').resolve().as_uri(), '--headless', '--convert-to', 'xlsx', '--outdir', str(out_dir), str(source)], check=True, stdout=subprocess.DEVNULL)
    actual = openpyxl.load_workbook(target, data_only=True)
    for address, expected in case['expected'].items():
        name, ref = address.rsplit('!', 1)
        value = actual[name][ref].value
        want = expected['error'] if isinstance(expected, dict) else expected
        if value != want: sys.exit(f'{case["id"]} {address}: {value!r} != {want!r}')
    for sheet in case['sheets']:
        worksheet = actual[sheet['name']]
        for array in sheet.get('arrays', []):
            values = [cell.value for row in worksheet[array['range']] for cell in row]
            expected = [value['error'] if isinstance(value, dict) else value for value in array['expected']]
            if values != expected:
                sys.exit(f'{case["id"]} {array["range"]}: {values!r} != {expected!r}')
    actual.close()
print(f'LibreOffice matches all vectors in {fixture.name}')
