import io, json, math, sys
from pathlib import Path
from zipfile import ZipFile
from lxml import etree
from openpyxl import Workbook, load_workbook
from openpyxl.utils import get_column_letter

cases = json.loads(Path(sys.argv[1]).read_text())["batchCases"]
part = "xl/worksheets/sheet1.xml"
sml = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
def coordinate(row, col):
    return f"{get_column_letter(col + 1)}{row}"

for case in cases:
    workbook = Workbook()
    for row, col, lexeme in case["input"]:
        workbook.active[coordinate(row, col)] = float(lexeme)
    original = io.BytesIO()
    workbook.save(original)
    with ZipFile(original) as archive:
        root = etree.fromstring(archive.read(part))
        references = {item.attrib["r"]: item.find(f"{sml}v") for item in root.iter(f"{sml}c")}
        for row, col, lexeme in case["input"]:
            references[coordinate(row, col)].text = lexeme
        input_xml = etree.tostring(root)
        requests = [(coordinate(row, col), lexeme) for row, col, lexeme in case["edits"]]
        accepted = len(requests) == len({key for key, _ in requests}) and all(
            key in references and math.isfinite(float(lexeme)) for key, lexeme in requests
        )
        assert accepted == case["accepted"], case["id"]
        if accepted:
            for key, lexeme in requests:
                references[key].text = lexeme
        else:
            assert etree.tostring(root) == input_xml
        modified = io.BytesIO()
        with ZipFile(modified, "w") as derived:
            for name in archive.namelist():
                derived.writestr(name, etree.tostring(root) if name == part else archive.read(name))
    loaded = load_workbook(modified)
    for row, col, lexeme in case["expected"]:
        key = coordinate(row, col)
        assert references[key].text == lexeme, (case["id"], key, references[key].text)
        assert loaded.active[key].value == float(lexeme), (case["id"], key, loaded.active[key].value)
print(f"openpyxl/lxml confirmed {len(cases)} sparse numeric batch fixtures")
