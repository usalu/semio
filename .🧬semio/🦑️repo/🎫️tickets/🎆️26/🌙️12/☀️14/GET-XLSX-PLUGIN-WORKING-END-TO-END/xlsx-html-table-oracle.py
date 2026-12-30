"""📊 Validates clipboard table geometry with lxml and portable text with Python CSV."""
import csv
import io
import json
from pathlib import Path
from subprocess import run
import sys

from lxml import html
from openpyxl import Workbook

def visible_text(node):
    if node.tag in {"table", "script", "style", "template"}:
        return ""
    if node.tag == "br":
        return "\n"
    return (node.text or "") + "".join(visible_text(child) + (child.tail or "") for child in node if isinstance(child.tag, str))

def cells(fragment):
    parsed = html.fragment_fromstring(fragment, create_parent="body")
    tables = parsed.xpath(".//table")
    if not tables:
        return None
    rows = tables[0].xpath("./tr | ./thead/tr | ./tbody/tr | ./tfoot/tr")
    offsets = {row: index for index, row in enumerate(rows)}
    positions = {}
    for y, row in enumerate(rows):
        section_rows = row.getparent().xpath("./tr")
        remaining = offsets[section_rows[-1]] - y + 1
        x = 0
        for cell in row.xpath("./th | ./td"):
            while (y, x) in positions:
                x += 1
            width = int(cell.get("colspan", 1))
            span = int(cell.get("rowspan", 1))
            height = min(remaining, span or remaining)
            positions.update({(a, b): "" for a in range(y, y + height) for b in range(x, x + width)})
            positions[y, x] = visible_text(cell)
            x += width
    if not positions:
        return None
    width = max(x for _, x in positions) + 1
    return [[positions.get((y, x), "") for x in range(width)] for y in range(len(rows))]

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
portable = []
for case in cases:
    if case.get("plain"):
        assert case["rows"] is None
        portable.append(case["plain"])
        continue
    actual = cells(case["html"])
    assert actual == case["rows"], (case["id"], actual)
    if actual is None:
        portable.append(None)
        continue
    stream = io.StringIO(newline="")
    csv.writer(stream, dialect="excel-tab", quoting=csv.QUOTE_ALL, lineterminator="\n").writerows(actual)
    assert list(csv.reader(io.StringIO(stream.getvalue()), dialect="excel-tab", strict=True)) == actual
    sheet = Workbook().active
    for row in actual:
        sheet.append(row)
    assert [[cell.value for cell in row] for row in sheet.iter_rows()] == actual
    encoded = stream.getvalue().removesuffix("\n")
    if len(sys.argv) > 2:
        got = run([sys.argv[2]], input=encoded, text=True, encoding="utf-8", capture_output=True, check=True).stdout
        decoded = [[bytes.fromhex(value).decode() for value in line.split("\t")] for line in got.splitlines()]
        assert decoded == actual, (case["id"], decoded)
    portable.append(encoded)

print(json.dumps(portable, ensure_ascii=False))
