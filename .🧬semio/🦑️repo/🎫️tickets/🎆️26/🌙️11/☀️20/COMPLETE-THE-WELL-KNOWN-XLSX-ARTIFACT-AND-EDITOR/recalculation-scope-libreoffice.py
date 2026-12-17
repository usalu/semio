"""🧮️ Verify formula-free edits and cross-worksheet recalculation independently."""

import json
from pathlib import Path
import subprocess
import sys

from openpyxl import Workbook, load_workbook


law = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
generated = Path(__file__).parent / "🗑️generated" / "recalculation-scope"
output = generated / "calculated"
output.mkdir(parents=True, exist_ok=True)
profile = (generated / "profile").resolve().as_uri()
for has_formula in [False, True]:
    name = "with-formula.xlsx" if has_formula else "without-formula.xlsx"
    workbook = Workbook()
    edited = workbook.active
    edited.title = law["sheet"]
    edited["A1"] = law["before"]
    dependent = workbook.create_sheet(law["dependentSheet"])
    if has_formula:
        dependent["A1"] = "=" + law["crossSheetFormula"]
    edited["A1"] = law["after"]
    workbook.save(generated / name)
    subprocess.run(
        ["soffice", "-env:UserInstallation=" + profile, "--headless", "--convert-to", "xlsx",
         "--outdir", str(output), str(generated / name)],
        check=True,
    )
    result = load_workbook(output / name, read_only=True, data_only=True)
    try:
        assert result[law["sheet"]]["A1"].value == law["after"]
        assert result[law["dependentSheet"]]["A1"].value == (law["cachedAfter"] if has_formula else None)
    finally:
        result.close()
print("LibreOffice and openpyxl agreed on both recalculation cases")
