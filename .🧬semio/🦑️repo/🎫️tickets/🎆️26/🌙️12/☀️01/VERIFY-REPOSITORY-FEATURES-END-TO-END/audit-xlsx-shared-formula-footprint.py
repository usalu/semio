"""📐 Count the forward and inverse rows for the shared-master clear witness."""

from pathlib import Path
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

generated = Path(__file__).resolve().parent / "🗑️generated"
sys.path.insert(0, str(generated / "openpyxl"))
from openpyxl.formula.translate import Translator


for profile in ("strict", "transitional"):
    with ZipFile(generated / f"schema-{profile}-shared-formula.xlsx") as package:
        sheet = ET.fromstring(package.read("xl/worksheets/sheet1.xml"))
    forms = {cell.get("r"): cell.find("{*}f") for cell in sheet.findall(".//{*}c")}
    master = forms["A1"]
    assert master.attrib == {"t": "shared", "ref": "A1:B1", "si": "0"}
    assert master.text == "C1+1"
    followers = {
        address: Translator("=" + master.text, origin="A1").translate_formula(address)
        for address, formula in forms.items()
        if address != "A1" and formula is not None
        and formula.get("t") == "shared" and formula.get("si") == master.get("si")
        and not formula.text
    }
    assert followers == {"B1": "=D1+1"}
    inverse = ["A1", *followers]
    assert 1 + len(inverse) == 3
    print(profile, "forward A1, restore", inverse, "total rows 3")
