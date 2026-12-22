from pathlib import Path
from openpyxl import Workbook,load_workbook
import subprocess,os
p=Path(__file__).parent/"🗑️generated/value-to-text-probe"
(p/"in").mkdir(parents=True,exist_ok=True); (p/"out").mkdir(parents=True,exist_ok=True)
w=Workbook()
for i,f in enumerate(['=VALUETOTEXT("Hello",0)','=VALUETOTEXT("Hello",1)','=VALUETOTEXT(1234.01234,0)','=VALUETOTEXT(TRUE,1)','=VALUETOTEXT(#VALUE!,1)'],1): w.active.cell(i,1,f)
w.save(p/"in/p.xlsx")
subprocess.run(["soffice","-env:UserInstallation="+(p/"profile").resolve().as_uri(),"--headless","--convert-to","xlsx","--outdir",str(p/"out"),str(p/"in/p.xlsx")],check=True,env={**os.environ,"LANG":"en_US.UTF-8","LC_ALL":"en_US.UTF-8"})
r=load_workbook(p/"out/p.xlsx",data_only=True)
print([r.active.cell(i,1).value for i in range(1,6)])
