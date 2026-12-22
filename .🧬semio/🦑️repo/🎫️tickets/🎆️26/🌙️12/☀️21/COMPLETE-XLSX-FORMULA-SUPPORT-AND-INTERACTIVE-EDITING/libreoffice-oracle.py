"""Calculate worksheet fixtures in LibreOffice and inspect the resulting XLSX caches."""
import json
import math
import os
from pathlib import Path
from shutil import which
from subprocess import run
import sys

from openpyxl import load_workbook
from xlsxwriter import Workbook

fixtures = Path(sys.argv[1])
output = Path(sys.argv[2]).resolve()
cases = json.loads(fixtures.read_text(encoding="utf-8"))
source = output / f"{fixtures.stem}.xlsx"
calculated = output / "libreoffice-output"
calculated.mkdir(exist_ok=True)

with Workbook(source, {"tmpdir": str(output), "use_future_functions": True}) as workbook:
    for index, case in enumerate(cases):
        sheet = workbook.add_worksheet(f"S{index + 1}")
        matrix = isinstance(case["result"], list)
        if matrix:
            for row, values in enumerate(([1, 2], [3, 4], [5, 6])):
                sheet.write_row(row, 0, values)
            row_count, col_count = len(case["result"]), len(case["result"][0])
            sheet.write_dynamic_array_formula(0, 3, row_count - 1, col_count + 2, "=" + case.get("oracleFormula", case["formula"]))
        else:
            sheet.write_column(0, 0, [2, "x", 4])
            sheet.write_dynamic_array_formula(0, 3, 0, 3, "=" + case.get("oracleFormula", case["formula"]))

binary = which("soffice")
if not binary:
    raise SystemExit("LibreOffice is unavailable")
result_path = calculated / source.name
result_path.unlink(missing_ok=True)
profile = (output / "lo-profile").as_uri()
proc = run([binary, "--headless", f"-env:UserInstallation={profile}", "--convert-to", "xlsx",
            "--outdir", str(calculated), str(source)], cwd=output, env={**os.environ, "TMPDIR": str(output)},
           check=True, capture_output=True, text=True, timeout=30)
if not result_path.exists():
    raise RuntimeError(proc.stdout + proc.stderr)

book = load_workbook(result_path, read_only=True, data_only=True)

def agrees(actual, expected):
    if isinstance(expected, bool):
        return actual is expected
    if isinstance(expected, str):
        return actual == expected or expected == "" and actual is None
    return isinstance(actual, (float, int)) and math.isclose(actual, expected, rel_tol=1e-12, abs_tol=1e-12)

failures = []
for index, case in enumerate(cases):
    sheet = book[f"S{index + 1}"]
    expected = case["result"]
    if isinstance(expected, list):
        actual = list(sheet.iter_rows(min_row=1, max_row=len(expected), min_col=4,
                                     max_col=3 + len(expected[0]), values_only=True))
        match = all(agrees(x, y) for a, b in zip(actual, expected) for x, y in zip(a, b))
    else:
        actual = sheet["D1"].value
        match = agrees(actual, expected)
    if not match:
        failures.append((case["formula"], actual, expected))
book.close()
for mismatch in failures:
    print(*mismatch, sep=" | ")
print(f"Verified {len(cases) - len(failures)}/{len(cases)} LibreOffice XLSX results")
raise SystemExit(bool(failures))
