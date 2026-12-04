"""🧪 Compare blank numeric worksheet values against OpenPyXL and actual extraction."""
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json, tempfile, subprocess, shutil, runpy
from openpyxl import Workbook, load_workbook
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
cases=json.loads(next(root.rglob("🧪️tests/🧫️fixtures/📋️shared-formulas/🔢️.json")).read_text())["cases"]
book=Workbook();book.active["A1"]=42;original=BytesIO();book.save(original)
for case in cases:
    out=BytesIO()
    with ZipFile(original) as src, ZipFile(out,"w") as dst:
        for name in src.namelist():
            data=src.read(name)
            if name=="xl/worksheets/sheet1.xml":
                assert b'<c r="A1" t="n"><v>42</v></c>' in data
                kind=(' t="'+case['type']+'"') if case['type'] else ''
                value='' if case['xml'] is None else '<v>'+case['xml']+'</v>'
                data=data.replace(b'<c r="A1" t="n"><v>42</v></c>',('<c r="A1"'+kind+'>'+value+'</c>').encode())
            dst.writestr(name,data)
    assert load_workbook(out).active['A1'].value==case['expected'],case
prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-empty-formula-cache.py'))
checks=[]
for c in cases:
    kind='None' if c['type'] is None else 'Some('+json.dumps(c['type'])+')'
    value='' if c['xml'] is None else 'nodes.push(el("v",'+json.dumps(c['xml'])+'));'
    expected='XlsxCellValue::Empty' if c['expected'] is None else 'XlsxCellValue::Number('+str(float(c['expected']))+')'
    checks.append('{let mut nodes=vec![];'+value+'assert_eq!(extract_cell_value(&nodes,&[],"",'+kind+',0,"sheet",&SharedFormulas::new(),None).unwrap(),'+expected+','+json.dumps(c['id'])+');}')
checks.append('{let nodes=vec![el("v"," ")];assert!(extract_cell_value(&nodes,&[],"",None,0,"sheet",&SharedFormulas::new(),None).is_err());}')
with tempfile.TemporaryDirectory(prefix='numeric-blank-',dir=Path(__file__).parent/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(prior['stubs']+prior['helpers']+prior['extract']+'fn main(){'+''.join(checks)+'}')
    subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60)
    subprocess.run([str(exe)],check=True,timeout=30)
print('OpenPyXL and actual-source blank numeric cases passed')
