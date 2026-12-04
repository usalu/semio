"""🧪 Compare real shared translator and language-agnostic fixture with OpenPyXL."""
from pathlib import Path
import json,runpy,subprocess,shutil,tempfile
from openpyxl.formula.translate import Translator
from openpyxl import load_workbook
from io import BytesIO
from zipfile import ZipFile
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-axis-format.py"));r=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx");fixture=json.loads(next(r.rglob("🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).read_text());cases=[c for c in fixture["translations"] if c["master"] in ["Table1[Column]+D5","A1[Value]+D5","XFD1048576[Value]+D5"]]
assert len(cases)==4
for c in cases: assert Translator("="+c["master"],origin=c["from"]).translate_formula(c["to"])=="="+c["expected"]
source=next(r.rglob("🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx"));edited=BytesIO()
with ZipFile(source) as src, ZipFile(edited,"w") as dst:
 for name in src.namelist():
  data=src.read(name)
  if name=="xl/worksheets/sheet1.xml":
   assert b"A1+Other!$A$1" in data and b"A2*2+$A$1" in data
   data=data.replace(b"A1+Other!$A$1",b"A1[Value]+D5").replace(b"A2*2+$A$1",b"XFD1048576[Value]+D5")
  dst.writestr(name,data)
sheet=load_workbook(edited,data_only=False)["Sheet1"]
assert sheet["D1"].value=="=A1[Value]+E5"
assert sheet["B3"].value=="=XFD1048576[Value]+D6"
lines=[]
for c in cases:
 dr=int(c["to"][1:])-int(c["from"][1:]);dc=ord(c["to"][0])-ord(c["from"][0]);lines.append("assert_eq!(translate_formula("+json.dumps(c["master"])+","+str(dr)+","+str(dc)+"),"+json.dumps(c["expected"])+");")
with tempfile.TemporaryDirectory(prefix="structured-shared-",dir=T/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(p["helpers"]+p["cold"]+"fn main(){"+"".join(lines)+"}");subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
