from pathlib import Path
from openpyxl.utils import get_column_letter
fixture = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/indexed-cells.tsv')
for line in fixture.read_text().splitlines():
    name, fixed, offset, length, values, ids, expected = line.split('\t')
    fixed, offset, length, values, ids = map(int, (fixed, offset, length, values, ids))
    logical = sorted(set(range(fixed)) | set(range(offset, offset + length)))
    valid = len(logical) == values == ids
    assert valid == (expected != '-'), name
    if valid:
        assert [int(value) for value in expected.split(',')] == logical, name
        addresses = [f'{get_column_letter(column + 1)}1' for column in logical]
        if name == 'frozen': assert addresses == ['A1', 'AE1', 'AF1']
    print(name, 'passed')
