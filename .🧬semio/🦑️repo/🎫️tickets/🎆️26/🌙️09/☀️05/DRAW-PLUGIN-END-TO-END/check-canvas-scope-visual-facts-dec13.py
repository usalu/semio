from pathlib import Path
from zipfile import ZipFile
import json,re,sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-scope-visual-facts-dec13.zip') as archive:
    paths=[n for n in archive.namelist() if n.endswith('.rs')]
    patched={n.rsplit('/',2)[-2]+'/'+n.rsplit('/',1)[-1]:archive.read(n).decode() for n in paths}
    assert len(patched)==4
    for source in patched.values():
        subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
cases=json.loads((ticket/'canvas-visual-facts-dec13.json').read_text())
inputs=[json.dumps(case,separators=(',',':'),ensure_ascii=False) for case in cases]
extra=(ticket/'check-canvas-scope-visual-facts-dec13.rs').read_text().replace('VISUAL_CASES',','.join(json.dumps(item,ensure_ascii=True) for item in inputs))
original=ticket/'check-canvas-mounted-producer-dec13.py'
script=original.read_text()
needle="member=scope['member']"
assert script.count(needle)==1
script=script.replace(needle,needle+'''\nbase_member=member
def member(archive,suffix):
    key='/'.join(suffix.split('/')[-2:])
    return patched[key] if key in patched else base_member(archive,suffix)
''',1)
needle="        ports=run_path(str(ticket/'extend-canvas-producer-scope-fixture-dec13.py'))['with_scope'](ports,archive,member)"
assert script.count(needle)==1
script=script.replace(needle,needle+'''\n        a='pub struct CanvasGroupPainter{layers:Vec<CanvasLayer>,rasters:Vec<(String,String)>,ops:CanvasCompactScopeBuffer}'
        b='pub struct CanvasGroupPainter{layers:Vec<CanvasLayer>,rasters:Vec<(String,String)>,ops:CanvasCompactScopeBuffer,checkerboard:bool,empty:bool}'
        assert ports.count(a)==1
        ports=ports.replace(a,b,1)
        a='_:Viewport,_:Rect,_:usize,_:usize,_:bool,_:bool,_:bool)->Self{Self{layers,ops,rasters}}'
        b='_:Viewport,_:Rect,_:usize,_:usize,_:bool,checkerboard:bool,empty:bool)->Self{Self{layers,ops,rasters,checkerboard,empty}}'
        assert ports.count(a)==1
        ports=ports.replace(a,b,1)
''',1)
needle='body+=tests'
assert script.count(needle)==1
script=script.replace(needle,needle+'\nbody+=extra',1)
script=script.replace("'--nocapture','mounted_producer'","'--nocapture','visual_scope_producer'",1)
old_argv=sys.argv
try:
    sys.argv=[str(original),'--scope']
    env={'__file__':str(original),'patched':patched,'extra':extra}
    exec(compile(script,str(original),'exec'),env)
finally:sys.argv=old_argv
seen={int(index):(int(checker),int(empty)) for index,checker,empty in re.findall(r'visual (\d+) (\d+) (\d+)',env['result'].stdout)}
assert len(seen)==len(cases),seen
with sqlite3.connect(':memory:') as db:
    for index,data in enumerate(inputs):
        expected=db.execute("select exists(select 1 from json_each(?) where json_extract(value,'$.kind')='polyline'),not exists(select 1 from json_each(?) where coalesce(json_extract(value,'$.role'),'')<>'meta')",(data,data)).fetchone()
        assert seen[index]==expected,(index,seen[index],expected)
print('SQLite',sqlite3.sqlite_version,'matched all visual facts')
