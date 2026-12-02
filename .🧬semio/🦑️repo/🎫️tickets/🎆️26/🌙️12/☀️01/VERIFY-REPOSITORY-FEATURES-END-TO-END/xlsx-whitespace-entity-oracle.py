"""🧪 Compare schema-valid SpreadsheetML text representations in Calamine."""
from pathlib import Path
from subprocess import run
import sys
from zipfile import ZipFile

root = Path(__file__).parent / "🗑️generated"
sys.path.insert(0, str(root / "calamine"))
from python_calamine import CalamineWorkbook

for profile in ("strict", "transitional"):
    source = root / f"schema-{profile}-pool.xlsx"
    schema = root / "xsd" / ("transitional/" if profile == "transitional" else "") / "sml.xsd"
    for variant, replacement in (("raw", "  Behalten  "), ("entities", "&#32;&#32;Behalten&#32;&#32;"), ("escaped", "_x0020__x0020_Behalten_x0020__x0020_")):
        target = root / f"space-{profile}-{variant}.xlsx"
        with ZipFile(source) as src, ZipFile(target, "w") as dst:
            for info in src.infolist():
                data = src.read(info.filename)
                if info.filename == "xl/worksheets/sheet1.xml":
                    data = data.replace(b"  Behalten  ", replacement.encode())
                    check = run(["xmllint", "--nonet", "--noout", "--schema", str(schema), "-"], input=data, capture_output=True)
                    assert check.returncode == 0, check.stderr.decode()
                dst.writestr(info, data)
        book = CalamineWorkbook.from_path(str(target))
        value = book.get_sheet_by_index(0).to_python(skip_empty_area=False)[0][1]
        print(profile, variant, repr(value))
