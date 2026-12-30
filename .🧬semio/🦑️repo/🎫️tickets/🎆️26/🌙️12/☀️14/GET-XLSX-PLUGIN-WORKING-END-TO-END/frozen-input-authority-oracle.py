from pathlib import Path
from openpyxl.utils import get_column_letter
fixture = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/frozen-axis-fixtures.tsv')
for line in fixture.read_text().splitlines():
    fields = line.split('\t')
    if fields[0] != 'late':
        continue
    _, total, frozen, offset, length, a, b, c, d = fields
    indices = list(range(int(a), int(b))) + list(range(int(c), int(d)))
    assert len(indices) == len(set(indices))
    addresses = [f'{get_column_letter(index + 1)}1' for index in indices]
    assert addresses == ['A1', 'B1', 'C1', 'U1', 'V1', 'W1', 'X1', 'Y1']
    print('late frozen input address order passed:', ', '.join(addresses))
