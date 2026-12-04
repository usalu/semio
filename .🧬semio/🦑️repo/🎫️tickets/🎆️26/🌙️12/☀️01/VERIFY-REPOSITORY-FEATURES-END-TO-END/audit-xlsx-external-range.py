"""🧪 Compare real shared translator and external-range fixtures with OpenPyXL."""
from pathlib import Path
import json,runpy,subprocess,shutil,tempfile
from io import BytesIO
from zipfile import ZipFile
from openpyxl import load_workbook
from openpyxl.formula.translate import Translator
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-axis-format.py"));r=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx");fixture=json.loads(next(r.rglob("🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json")).read_text());cases=[c for c in fixture["translations"] if ":[Book.xlsx]Sheet1!F9" in c["master"]];assert len(cases)==4
for c in cases: assert Translator("="+c["master"],origin=c["from"]).translate_formula(c["to"])=="="+c["expected"]
source=next(r.rglob("🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx"));edited=BytesIO()
with ZipFile(source) as src, ZipFile(edited,"w") as dst:
 for name in src.namelist():
  data=src.read(name)
  if name=="xl/worksheets/sheet1.xml":
   assert b"A1+Other!$A$1" in data;data=data.replace(b"A1+Other!$A$1",b"D5:[Book.xlsx]Sheet1!F9")
  dst.writestr(name,data)
assert load_workbook(edited,data_only=False)["Sheet1"]["D1"].value=="=D5:[Book.xlsx]Sheet1!G9"
lines=[]
for c in cases:
 dr=int(c["to"][1:])-int(c["from"][1:]);dc=ord(c["to"][0])-ord(c["from"][0]);lines.append("assert_eq!(translate_formula("+json.dumps(c["master"])+","+str(dr)+","+str(dc)+"),"+json.dumps(c["expected"])+");")
with tempfile.TemporaryDirectory(prefix="external-range-",dir=T/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(p["helpers"]+p["cold"]+"fn main(){"+"".join(lines)+"}");subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
