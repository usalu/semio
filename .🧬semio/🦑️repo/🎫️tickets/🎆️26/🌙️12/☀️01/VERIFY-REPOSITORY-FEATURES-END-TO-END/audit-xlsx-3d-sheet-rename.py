"""🧪 Check actual sheet-rename logic and an OpenPyXL workbook oracle."""
from pathlib import Path
import json
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).parent
sys.path.insert(0, str(root / "🗑️generated" / "openpyxl"))
from openpyxl import Workbook, load_workbook
from openpyxl.formula.tokenizer import Tokenizer

cases = json.loads(next(Path("✏️s").rglob("📋️shared-formulas/🔣️.json")).read_text())["sheetSpanRenames"]
source = next(Path("✏️s").rglob("📋️shared-formula/🦀️.rs")).read_text()
source = source[source.index("fn quoted_end("):source.index("struct Part {")]
stub = """const XLSX_MAX_COLUMN:u32=16383;const XLSX_MAX_ROW:u32=1048576;
fn column_index(value:&str)->Option<u32>{let mut n=0u32;for c in value.bytes(){if !c.is_ascii_alphabetic(){return None}n=n.checked_mul(26)?.checked_add(u32::from(c.to_ascii_uppercase()-b'A'+1))?}n.checked_sub(1)}
"""
def rust(value): return json.dumps(value, ensure_ascii=False)
checks = "\n".join(f"assert_eq!(rewrite_sheet_references({rust(c['formula'])},{rust(c['from'])},Some({rust(c['to'])}),&[]),{rust(c['expected'])},\"case {i}\");" for i,c in enumerate(cases))
with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as workspace:
    directory = Path(workspace)
    code = directory / "law.rs"
    code.write_text(stub + source + "\nfn main(){\n" + checks + "\n}")
    subprocess.run([shutil.which("rustc"), "--edition=2021", "-A", "warnings", str(code), "-o", str(directory / "law")], check=True)
    subprocess.run([str(directory / "law")], check=True)
    workbook = Workbook()
    sheet = workbook.active
    for row, case in enumerate(cases, 1):
        formula = "=" + case["expected"]
        assert Tokenizer(formula).items
        sheet.cell(row, 1, formula)
    path = directory / "oracle.xlsx"
    workbook.save(path)
    reopened = load_workbook(path, data_only=False)
    for row, case in enumerate(cases, 1):
        assert reopened.active.cell(row, 1).value == "=" + case["expected"]
print(f"{len(cases)} actual-source 3-D rename cases match the neutral fixture and OpenPyXL round trip")
