"""📊 Check unsupported chart disclosures against separately authored workbooks."""
import json
import os
import subprocess
import sys
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path
from openpyxl import load_workbook

here = Path(__file__).parent
packing = {"__file__": __file__}
exec((here / "chart-line-multi-marker-oracle.py").read_text(encoding="utf-8").split("for case in suite")[0], packing)
path, reader = map(Path, sys.argv[1:])
fixture = json.loads((path / "chart-preview-disclosure.json").read_text())
output = here / "🗑️generated"
namespace = "{http://schemas.openxmlformats.org/drawingml/2006/chart}"
drawing_namespace = "{http://schemas.openxmlformats.org/drawingml/2006/main}"
for case in fixture["cases"]:
    book = load_workbook(path / "column-categories.xlsx")
    chart = book.active._charts[0]
    chart.title = case["title"]
    chart.grouping = case["grouping"]
    chart.ser[:] = chart.ser[:1]
    chart.ser[0].cat = None
    if not case["cached"]:
        chart.ser[0].val.numRef.numCache = None
    candidate = output / f'preview-chart-{case["id"]}.xlsx'
    book.save(candidate)
    reopened = load_workbook(candidate).active._charts[0]
    assert reopened.grouping == case["grouping"]
    assert bool(reopened.ser[0].val.numRef.numCache) == case["cached"]
    assert (reopened.anchor._from.col, reopened.anchor._from.row) == (4, 2)
    with zipfile.ZipFile(candidate) as package:
        raw = ET.fromstring(package.read("xl/charts/chart1.xml"))
    assert [node.text for node in raw.findall(f".//{namespace}title//{drawing_namespace}t")] == [case["title"]]
    data = output / f'preview-chart-{case["id"]}.bin'
    data.write_bytes(packing["pack_node"](raw))
    results = subprocess.check_output([reader, data], env={**os.environ, "CHART_DISCLOSURE": "1"}, text=True).splitlines()
    assert results[:3] == [case["kind"], case["captions"]["en"], case["captions"]["de"]], (case["id"], results)
print(f'{len(fixture["cases"])} independent and actual-source chart disclosures passed')
