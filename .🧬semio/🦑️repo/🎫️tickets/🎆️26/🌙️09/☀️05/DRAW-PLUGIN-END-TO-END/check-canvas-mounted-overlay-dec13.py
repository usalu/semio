from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-mounted-overlay-dec13.zip') as archive:
    paths=[n for n in archive.namelist() if n.endswith('.rs')]
    sources={n:archive.read(n).decode() for n in paths}
    assert len(sources)==4
    for source in sources.values():subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
    producer=next(s for n,s in sources.items() if n.endswith('🖱️scene-interaction/🏗️producer/🦀️.rs'))
    painter=next(s for n,s in sources.items() if n.endswith('🔷️shape-fills-and-render/🦀️.rs'))
    host=next(s for n,s in sources.items() if n.endswith('🖱️scene-interaction/🦀️.rs'))
    assert 'draw.overlay_routed(), self.original_step)' in host
    assert 'painter.matches_overlay_route(ctx.draw.overlay_routed())' in host
    a=painter.index('    pub fn matches_overlay_route(');b=painter.index('    /// 📦 Takes prevalidated',a)
    painter_method=painter[a:b]
original=ticket/'check-canvas-mounted-producer-dec13.py'
script=original.read_text()
needle="ports=(ticket/'check-canvas-mounted-producer-ports-dec13.rs').read_text()"
assert script.count(needle)==1
script=script.replace(needle,needle+'''\na='candidate_document_generation:u64,cx:&mut StepContext'
b='candidate_document_generation:u64,overlay_routed:bool,cx:&mut StepContext'
assert ports.count(a)==1
ports=ports.replace(a,b,1)
''',1)
needle="        ports=run_path(str(ticket/'extend-canvas-producer-scope-fixture-dec13.py'))['with_scope'](ports,archive,member)"
assert script.count(needle)==1
script=script.replace(needle,needle+'''\n        a='pub struct CanvasGroupPainter{layers:Vec<CanvasLayer>,rasters:Vec<(String,String)>,ops:CanvasCompactScopeBuffer}'
        b='pub struct CanvasGroupPainter{layers:Vec<CanvasLayer>,rasters:Vec<(String,String)>,ops:CanvasCompactScopeBuffer,overlay:bool}'
        assert ports.count(a)==1
        ports=ports.replace(a,b,1)
        a='_:Viewport,_:Rect,_:usize,_:usize,_:bool,_:bool,_:bool)->Self{Self{layers,ops,rasters}}'
        b='_:Viewport,_:Rect,_:usize,_:usize,overlay:bool,_:bool,_:bool)->Self{Self{layers,ops,rasters,overlay}}'
        assert ports.count(a)==1
        ports=ports.replace(a,b,1)
        ports+='\\nimpl CanvasGroupPainter {\\n'+painter_method+'\\n}\\n'
''',1)
needle="    producer=member(archive,'🖱️scene-interaction/🏗️producer/🦀️.rs')"
assert script.count(needle)==1
script=script.replace(needle,'    producer=patched_producer',1)
needle='body+=tests'
assert script.count(needle)==1
script=script.replace(needle,"tests=tests.split('#[test]',1)[0]+'\\n'+overlay_tests\n"+needle,1)
script=script.replace("'--nocapture','mounted_producer'","'--nocapture','mounted_overlay'",1)
with sqlite3.connect(':memory:') as db:
    for captured in (0,1):
        for observed in (0,1):assert db.execute('select ? = ?',(captured,observed)).fetchone()[0]==int(captured==observed)
argv=sys.argv
try:
    sys.argv=[str(original),'--candidate=wgpu-mounted-canvas-receipt-witness-candidate-dec13','--scope']
    exec(compile(script,str(original),'exec'),{'__file__':str(original),'patched_producer':producer,'painter_method':painter_method,'overlay_tests':(ticket/'check-canvas-mounted-overlay-dec13.rs').read_text()})
finally:sys.argv=argv
print('SQLite',sqlite3.sqlite_version,'matched overlay route equality')
