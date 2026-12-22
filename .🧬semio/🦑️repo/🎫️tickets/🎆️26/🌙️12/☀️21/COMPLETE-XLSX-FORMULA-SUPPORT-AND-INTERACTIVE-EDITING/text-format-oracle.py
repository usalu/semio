from pathlib import Path
import json, os, subprocess
from openpyxl import Workbook, load_workbook

root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🧪️tests"
cases = json.loads((base / "text-format-cases.json").read_text())
out = Path(__file__).parent / "🗑️generated/text-oracle"
(out / "in").mkdir(parents=True, exist_ok=True)
(out / "out").mkdir(parents=True, exist_ok=True)
w = Workbook()
for i, case in enumerate(cases, 1):
    mask = case["format"].replace('"', '""')
    w.active.cell(i, 1, f'=TEXT({case["value"]},"{mask}")')
w.save(out / "in/text.xlsx")
subprocess.run(["soffice", "-env:UserInstallation=" + (out / "profile").as_uri(), "--headless", "--convert-to", "xlsx", "--outdir", str(out / "out"), str(out / "in/text.xlsx")], check=True, env={**os.environ, "LANG":"en_US.UTF-8", "LC_ALL":"en_US.UTF-8"})
r = load_workbook(out / "out/text.xlsx", data_only=True)
for i, case in enumerate(cases, 1):
    got = r.active.cell(i, 1).value
    assert got == case["expected"], (case, got)
print(f"LibreOffice verified {len(cases)} TEXT cases")
