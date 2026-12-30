from pathlib import Path
from xml.etree import ElementTree as ET
from openpyxl.worksheet.views import SheetView

fixture = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/frozen-grid-fixture.tsv')
for line in fixture.read_text().splitlines():
    name, state, x, y, rows, columns, xml = line.split('\t')
    pane = SheetView.from_tree(ET.fromstring(xml)).pane
    assert pane.state == state, name
    if rows != '-':
        assert int(pane.ySplit or 0) == int(rows), name
        assert int(pane.xSplit or 0) == int(columns), name
    print(name, 'passed')
