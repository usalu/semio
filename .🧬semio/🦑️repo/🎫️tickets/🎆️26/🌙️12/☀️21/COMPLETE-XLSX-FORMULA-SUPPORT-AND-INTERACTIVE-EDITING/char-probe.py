from pathlib import Path
from openpyxl import Workbook,load_workbook
import subprocess,os
p=Path(__file__).parent/"🗑️generated/char-probe"
(p/"in").mkdir(parents=True,exist_ok=True); (p/"out").mkdir(parents=True,exist_ok=True)
w=Workbook()
for i,n in enumerate([65,127,128,129,130,141,143,144,157,160,255],1):
 w.active.cell(i,1,f"=CODE(CHAR({n}))"); w.active.cell(i,2,f"=UNICODE(CHAR({n}))")
w.save(p/"in/p.xlsx")
subprocess.run(["soffice","-env:UserInstallation="+(p/"profile").resolve().as_uri(),"--headless","--convert-to","xlsx","--outdir",str(p/"out"),str(p/"in/p.xlsx")],check=True,env={**os.environ,"LANG":"en_US.UTF-8","LC_ALL":"en_US.UTF-8"})
r=load_workbook(p/"out/p.xlsx",data_only=True)
for i,n in enumerate([65,127,128,129,130,141,143,144,157,160,255],1): print(n,repr(r.active.cell(i,1).value),repr(r.active.cell(i,2).value))
