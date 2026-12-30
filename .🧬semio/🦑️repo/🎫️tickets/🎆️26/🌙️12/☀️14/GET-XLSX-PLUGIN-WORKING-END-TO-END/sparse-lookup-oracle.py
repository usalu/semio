"""🔎 Check neutral sparse lookup cases through LibreOffice caches."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import openpyxl

fixture = json.loads(Path(sys.argv[1]).read_text())
output = Path(__file__).parent / "🗑️generated"
output.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=output) as directory:
    work = Path(directory)
    source = work / "in"
    source.mkdir()
    for case in fixture["cases"]:
        workbook = openpyxl.Workbook()
        workbook.remove(workbook.active)
        for sheet in case["sheets"]:
            worksheet = workbook.create_sheet(sheet["name"])
            for address, value in sheet["cells"].items():
                worksheet[address] = value
        workbook.save(source / "lookups.xlsx")
        subprocess.run(["soffice", "--headless", f"-env:UserInstallation={(work / 'profile').as_uri()}",
                        "--convert-to", "xlsx:Calc MS Excel 2007 XML", "--outdir", str(work),
                        str(source / "lookups.xlsx")], check=True, capture_output=True, timeout=30)
        calculated = openpyxl.load_workbook(work / "lookups.xlsx", data_only=True)
        for coordinate, expected in case["expected"].items():
            sheet, address = coordinate.rsplit("!", 1)
            cell = calculated[sheet][address]
            if isinstance(expected, dict):
                assert cell.data_type == "e", (coordinate, cell.value)
                expected = expected["error"]
            assert cell.value == expected, (coordinate, cell.value, expected)
        print(f"LibreOffice agreed on {len(case['expected'])} lookup and comparison cells")
