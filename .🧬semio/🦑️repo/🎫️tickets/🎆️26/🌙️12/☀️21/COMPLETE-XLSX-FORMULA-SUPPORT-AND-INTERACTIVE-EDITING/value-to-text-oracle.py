from pathlib import Path
from openpyxl import Workbook,load_workbook
import subprocess,os,json
root=Path(__file__).resolve().parents[7]
base=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🧪️tests"
cases=json.loads((base/"value-to-text.json").read_text())
p=Path(__file__).parent/"🗑️generated/value-to-text-oracle"
(p/"in").mkdir(parents=True,exist_ok=True); (p/"out").mkdir(parents=True,exist_ok=True)
w=Workbook()
for i,c in enumerate(cases,1): w.active.cell(i,1,"="+c["oracle"])
w.save(p/"in/p.xlsx"); (p/"out/p.xlsx").unlink(missing_ok=True)
subprocess.run(["soffice","-env:UserInstallation="+(p/"profile").resolve().as_uri(),"--headless","--convert-to","xlsx","--outdir",str(p/"out"),str(p/"in/p.xlsx")],check=True,env={**os.environ,"LANG":"en_US.UTF-8","LC_ALL":"en_US.UTF-8"})
r=load_workbook(p/"out/p.xlsx",data_only=True)
for i,c in enumerate(cases,1): assert r.active.cell(i,1).value==c["expected"],(c,r.active.cell(i,1).value)
print(f"LibreOffice equivalent expressions verified {len(cases)} scalar cases")
