"""🔤 Compare raw SpreadsheetML Xstring spellings with an independent workbook reader."""

import json
from pathlib import Path
import sys
from xml.etree import ElementTree
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parent / "🗑️generated"
sys.path.insert(0, str(ROOT / "calamine"))
from python_calamine import CalamineWorkbook


CASES_FILE = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧪️tests/🧫️fixtures/escaped-cell-text/cases.json")
FIXTURE = json.loads(CASES_FILE.read_text(encoding="utf-8"))
CASES = {case["storage"]: case for case in FIXTURE["cases"]}
WORKSHEET = "xl/worksheets/sheet1.xml"
SHARED_STRINGS = "xl/sharedStrings.xml"


def audit(profile, field, kind):
    """📗 Create an escaped-text witness for one conformance class and verify both decodings."""
    before = ROOT / f"schema-{profile}-pool.xlsx"
    witness = ROOT / f"schema-{profile}-{kind}.xlsx"
    replacements = {
        WORKSHEET: (b"<t>ID</t>", f'<t>{CASES["inline"][field]}</t>'.encode()),
        SHARED_STRINGS: (b"<t>  Pool  </t>", f'<t>{CASES["shared"][field]}</t>'.encode()),
    }
    with ZipFile(before) as source, ZipFile(witness, "w") as output:
        for info in source.infolist():
            contents = source.read(info)
            if info.filename in replacements:
                old, new = replacements[info.filename]
                assert contents.count(old) == 1, (profile, info.filename)
                contents = contents.replace(old, new)
            output.writestr(info, contents)
    with ZipFile(witness) as archive:
        worksheet = ElementTree.fromstring(archive.read(WORKSHEET))
        strings = ElementTree.fromstring(archive.read(SHARED_STRINGS))
        inline_cell = worksheet.find(f'.//{{*}}c[@r="{CASES["inline"]["address"]}"]')
        shared_cell = worksheet.find(f'.//{{*}}c[@r="{CASES["shared"]["address"]}"]')
        shared_index = int(shared_cell.find("./{*}v").text)
        assert inline_cell.find("./{*}is/{*}t").text == CASES["inline"]["xml"]
        assert strings.findall("./{*}si/{*}t")[shared_index].text == CASES["shared"]["xml"]
    workbook = CalamineWorkbook.from_path(str(witness))
    cells = workbook.get_sheet_by_index(0).to_python()[0]
    assert len(workbook.sheet_names) == 2, workbook.sheet_names
    for case in CASES.values():
        value = cells[ord(case["address"][0]) - ord("A")]
        assert value == case["value"], (profile, case["id"], value)
        print(f'{profile} {kind}: {case["address"]} {case[field]!r} -> {value!r}')


if __name__ == "__main__":
    for conformance in FIXTURE["profiles"]:
        audit(conformance, "xml", "escaped-text")
        audit(conformance, "fragmentedXml", "cdata-text")
