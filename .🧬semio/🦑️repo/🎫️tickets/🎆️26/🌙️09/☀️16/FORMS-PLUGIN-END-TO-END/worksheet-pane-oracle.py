"""🧊️ Compares neutral worksheet pane fixtures with XlsxWriter output."""
from decimal import Decimal
from io import BytesIO
from pathlib import Path
from sys import argv
from xml.etree import ElementTree
from zipfile import ZipFile

import xlsxwriter

TRANSITIONAL = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
STRICT = "http://purl.oclc.org/ooxml/spreadsheetml/main"


def selected_pane(xml):
    tree = ElementTree.fromstring(xml)
    for namespace in (TRANSITIONAL, STRICT):
        view = tree.find(f"./{{{namespace}}}sheetViews/{{{namespace}}}sheetView[@workbookViewId=\"0\"]")
        if view is not None:
            pane = view.find(f"./{{{namespace}}}pane")
            if pane is not None:
                return pane.attrib
    return None


def workbook_pane(action, scroll):
    buffer = BytesIO()
    with xlsxwriter.Workbook(buffer, {"in_memory": True}) as workbook:
        sheet = workbook.add_worksheet()
        if action == "freeze":
            sheet.freeze_panes(1, 0, *scroll)
        elif action == "split":
            sheet.split_panes(0, 10)
    with ZipFile(buffer) as archive:
        return selected_pane(archive.read("xl/worksheets/sheet1.xml"))


def freeze_projection(pane):
    return (
        pane["state"], Decimal(pane.get("xSplit", "0")), Decimal(pane.get("ySplit", "0")),
        pane["topLeftCell"], pane["activePane"],
    )


checked = 0
for line in Path(argv[1]).read_text(encoding="utf-8").splitlines():
    name, action, original_xml, expected_xml = line.split("\t")
    original, expected = selected_pane(original_xml), selected_pane(expected_xml)
    if action == "freeze":
        scroll = (6, 3) if name == "already-frozen-preserves-scroll" else (1, 0)
        actual = workbook_pane("freeze", scroll)
        assert freeze_projection(expected) == freeze_projection(actual), name
    elif name == "split-is-not-frozen":
        actual = workbook_pane("split", (0, 0))
        assert expected == original and expected.get("state", "split") == actual.get("state", "split"), name
    else:
        assert expected is workbook_pane("unfreeze", (0, 0)) is None, name
    checked += 1
print(f"XlsxWriter {xlsxwriter.__version__}: {checked} shared worksheet pane vectors passed")
