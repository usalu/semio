from io import BytesIO
from pathlib import Path
from zipfile import ZipFile

from lxml import etree
from openpyxl import Workbook, load_workbook

fixture = next(Path("✏️s").rglob("pane-fixture.tsv"))
book = Workbook()
base = BytesIO()
book.save(base)

def open_sheet(xml):
    result = BytesIO()
    with ZipFile(base) as original, ZipFile(result, "w") as archive:
        for path in original.namelist():
            archive.writestr(path, xml if path == "xl/worksheets/sheet1.xml" else original.read(path))
    return load_workbook(result).active

for row in fixture.read_text().splitlines():
    name, action, original, expected = row.split("\t")
    if name not in ("freeze-missing-views", "freeze-missing-view-id", "unfreeze-missing-view"):
        continue
    namespace = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
    observed = etree.fromstring(expected.encode()).xpath("s:sheetViews/s:sheetView/@workbookViewId", namespaces=namespace)
    if action == "freeze":
        assert "0" in observed
        parsed = open_sheet(expected)
        view = next(view for view in parsed.views.sheetView if view.workbookViewId == 0)
        assert (view.pane.ySplit, view.pane.topLeftCell, view.pane.state) == (1, "A2", "frozen")
        assert observed == (["0"] if name == "freeze-missing-views" else ["1", "0"])
    else:
        assert original == expected and not observed
        assert open_sheet(expected).freeze_panes is None
    print(name)
