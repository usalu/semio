"""📐 Compare authored worksheet-name cases with independent XLSX and XML writers."""

import io
import json
import pathlib
import sys

import openpyxl
import xlsxwriter
from lxml import etree
from xlsxwriter.exceptions import DuplicateWorksheetName, InvalidWorksheetName

cases = json.loads(pathlib.Path(sys.argv[1]).read_text())
for case in cases:
    for operation in ("insert", "rename"):
        expected = case.get("insertResult", case["result"]) if operation == "insert" else case["result"]
        name = case["name"]
        peers = [sheet for sheet in case["sheets"] if operation == "insert" or sheet != case["rename"]]
        match case["oracle"]:
            case "xml":
                try:
                    etree.Element("sheet", name=name)
                except ValueError:
                    actual = "invalid"
                else:
                    actual = "applied"
            case "utf16":
                actual = "invalid" if len(name.encode("utf-16-le")) // 2 > 31 else "applied"
            case "blank":
                actual = "invalid" if not name.strip() else "applied"
            case "xlsxwriter":
                output = io.BytesIO()
                with xlsxwriter.Workbook(output, {"in_memory": True}) as workbook:
                    for peer in peers:
                        workbook.add_worksheet(peer)
                    try:
                        workbook.add_worksheet(name)
                    except DuplicateWorksheetName:
                        actual = "duplicate"
                    except InvalidWorksheetName:
                        actual = "invalid"
                    else:
                        actual = "applied"
                if actual == "applied":
                    loaded = openpyxl.load_workbook(io.BytesIO(output.getvalue()))
                    assert loaded.sheetnames == [*peers, name], case["case"]
                    loaded.close()
            case _:
                raise AssertionError(case)
        assert actual == expected, (case["case"], operation, expected, actual)
print(f"Independent oracles matched {len(cases) * 2} cases")
