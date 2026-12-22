from pathlib import Path
import json, os, subprocess
from openpyxl import Workbook, load_workbook
root=Path(__file__).resolve().parents[7]
base=root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🧪️tests"
cases=json.loads((base/"windows-1252.json").read_text())
for case in cases:
    try:
        decoded=bytes([case["byte"]]).decode("cp1252"); assert case["defined"]; assert ord(decoded)==case["unicode"]; assert decoded.encode("cp1252")==bytes([case["byte"]])
    except UnicodeDecodeError:
        assert not case["defined"] and case["unicode"]==case["byte"]
assert [c["byte"] for c in cases if not c["defined"]]==[129,141,143,144,157]
out=Path(__file__).parent/"🗑️generated/char-code-oracle"
(out/"in").mkdir(parents=True,exist_ok=True); (out/"out").mkdir(parents=True,exist_ok=True)
checks=[("CODE(CHAR(1))",1),("CODE(CHAR(65))",65),("CODE(CHAR(127))",127),("CODE(CHAR(2.9))",2),("CHAR(256)","#VALUE!")]
w=Workbook()
for i,(formula,_) in enumerate(checks,1): w.active.cell(i,1,"="+formula)
w.save(out/"in/char.xlsx")
(out/"out/char.xlsx").unlink(missing_ok=True)
subprocess.run(["soffice","-env:UserInstallation="+(out/"profile").resolve().as_uri(),"--headless","--convert-to","xlsx","--outdir",str(out/"out"),str(out/"in/char.xlsx")],check=True,env={**os.environ,"LANG":"en_US.UTF-8","LC_ALL":"en_US.UTF-8"})
r=load_workbook(out/"out/char.xlsx",data_only=True)
for i,(formula,expected) in enumerate(checks,1):
    got=r.active.cell(i,1).value
    assert got==expected,(formula,got,expected)
print(f"Python CP1252 verified 250 mappings; LibreOffice verified {len(checks)} ASCII and boundary cases")
