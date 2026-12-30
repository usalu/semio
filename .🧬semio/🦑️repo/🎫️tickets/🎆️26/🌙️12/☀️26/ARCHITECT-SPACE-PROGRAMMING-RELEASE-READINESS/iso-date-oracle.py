from datetime import date, datetime, time
from json import loads
from pathlib import Path
from openpyxl.utils.datetime import CALENDAR_MAC_1904, CALENDAR_WINDOWS_1900, to_excel

root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📅️iso-date/🧪️tests/cases.json'
cases = loads(fixture.read_text(encoding='utf-8'))['cases']
checked = 0
for case in cases:
    if 'kind' not in case:
        continue
    text = case['text']
    value = {'date': date.fromisoformat, 'time': time.fromisoformat, 'datetime': datetime.fromisoformat}[case['kind']](text)
    for key, epoch in [('serial1900', CALENDAR_WINDOWS_1900), ('serial1904', CALENDAR_MAC_1904)]:
        actual = to_excel(value, epoch)
        assert abs(actual - case[key]) < 1e-10, (text, key, actual, case[key])
        checked += 1
assert checked == 18, checked
print(f'openpyxl checked {checked} independent epoch projections')
