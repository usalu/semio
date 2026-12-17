"""🧪 Exercise the concrete Canvas producer with genuine Viewer source and scoped frame ports."""
from pathlib import Path
from zipfile import ZipFile
from tempfile import TemporaryDirectory
import subprocess
import json
import re
import sqlite3
import sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
if any(not arg.startswith('--') for arg in sys.argv[1:]):
    raise SystemExit('positional candidate arguments are unsupported; use --candidate=<name>')
requested=[arg.split('=',1)[1] for arg in sys.argv[1:] if arg.startswith('--candidate=')]
assert len(requested)<=1 and all(name.replace('-','').isalnum() for name in requested)
candidate=out/((requested[0] if requested else 'wgpu-mounted-canvas-admission-candidate-dec13')+'.zip')
print('Mounted producer candidate:',candidate.name,flush=True)
original=ticket/'check-canvas-source-native-drive-dec13.py'
with ZipFile(candidate) as selected:
    selected_names=selected.namelist()
    def contains(suffix):return any(name.endswith(suffix) for name in selected_names)
    typed_archive=candidate if all(contains(s) for s in ('🧺️typed-layers/🦀️.rs','🧺️typed-layers/🧷️native/🦀️.rs')) else out/'wgpu-mounted-canvas-private-painter-candidate-dec13.zip'
    drive_archive=candidate if all(contains(s) for s in ('🌉️source-bridge/🦀️.rs','🔁️native-drive/🦀️.rs')) else out/'wgpu-canvas-source-native-drive-dec13.zip'
print('Typed/native source:',typed_archive.name,'bridge/drive source:',drive_archive.name,flush=True)
scope={'__file__':str(original),'typed_archive':typed_archive,'drive_archive':drive_archive}
parser_workspace=TemporaryDirectory(prefix='fg-lib-',dir=out)
prefix=original.read_text().split('\nwith TemporaryDirectory',1)[0].replace('json-bridge-drive-lib',Path(parser_workspace.name).name)
prefix=prefix.replace("out/'wgpu-mounted-canvas-private-painter-candidate-dec13.zip'",'typed_archive')
prefix=prefix.replace("out/'wgpu-canvas-source-native-drive-dec13.zip'",'drive_archive')
exec(compile(prefix,str(original),'exec'),scope)
body=scope['body']
ns=scope['ns']
member=scope['member']
with ZipFile(candidate) as selected, ZipFile(out/'wgpu-canvas-raster-source-pairs-dec13.zip') as fallback:
    for suffix in ('🧮️canvas-layer-records/🦀️.rs','🖼️canvas-raster-sources/🦀️.rs'):
        matches=[n for n in selected.namelist() if n.endswith(suffix)]
        if matches:
            assert len(matches)==1
            old=member(fallback,suffix);new=selected.read(matches[0]).decode()
            if old!=new:
                assert body.count(old)==1,(suffix,body.count(old))
                body=body.replace(old,new,1)
                print('Candidate source replaced differing fallback:',suffix,flush=True)
            else:print('Candidate source matches fallback:',suffix,flush=True)
        else:print('Candidate missing source; using isolated fallback:',suffix,flush=True)
    for module,next_module,suffix in (
        ('canvas_raster_source_sort','canvas_raster_source_sequence','🗂️raster-sort/🦀️.rs'),
        ('canvas_raster_source_sequence','canvas_raster_paired_native','🧺️raster-sequence/🦀️.rs'),
        ('canvas_raster_paired_native','canvas_mounted_source_acquire','🧺️raster-sequence/🧷️native/🦀️.rs'),
    ):
        matches=[n for n in selected.namelist() if n.endswith(suffix)]
        if not matches:
            print('Candidate missing module; using isolated fallback:',suffix,flush=True);continue
        assert len(matches)==1
        start=body.index('mod '+module+' {\n')
        end=body.index('\nmod '+next_module+' {',start)
        body=body[:start]+'mod '+module+' {\n'+selected.read(matches[0]).decode()+'\n}'+body[end:]
        print('Candidate module:',suffix,flush=True)
with ZipFile(candidate) as archive:
    source=member(archive,'📥️source-acquire/🦀️.rs').split('#[path = "🪪️pointer/🦀️.rs"]',1)[0]
    custody=member(archive,'📥️source-acquire/📤️custody/🦀️.rs')
    handoff=member(archive,'🖱️scene-interaction/🤝️handoff/🦀️.rs')
    producer=member(archive,'🖱️scene-interaction/🏗️producer/🦀️.rs')
start=body.index('mod canvas_mounted_source_acquire {')
end=body.index('const VIEWER_LAYERS:',start)
pointer='''
pub mod pointer {
 pub mod camera {
  use super::super::CanvasMountedSourceClaim;
  use crate::scene_slots::SceneSlot;
  pub struct CanvasMountedCameraSource<'a>{pub claim:CanvasMountedSourceClaim,pub slot:&'a SceneSlot<'a>,pub window_id:&'a str,
    pub window_generation:u64,pub document_generation:u64}
 }
}
'''
body=body[:start]+'mod canvas_mounted_source_acquire {\n'+source+'\npub mod custody {\n'+custody+'\n}\n'+pointer+'\n}\n'+body[end:]
body+='\nuse bridge as canvas_source_sequence_bridge;\n'
ports=(ticket/'check-canvas-mounted-producer-batch-ports-dec13.rs').read_text()
has_overlay_route='overlay_routed:bool,cx:&mut StepContext' in producer
if has_overlay_route:
    before='candidate_document_generation:u64,cx:&mut StepContext'
    assert ports.count(before)==1
    ports=ports.replace(before,'candidate_document_generation:u64,overlay_routed:bool,cx:&mut StepContext',1)
has_tree_witness='pub tree_incarnation:u64' in source
has_layout_epoch='pub layout_epoch:u64' in source
assert not has_layout_epoch or has_tree_witness
if has_tree_witness:
    ports=ports.replace('pub content_revision:u64,rect:', 'pub content_revision:u64,pub source_stamp:u64,pub tree_incarnation:u64,rect:')
    ports=ports.replace('pub content_revision:u64,pub rect:', 'pub content_revision:u64,pub source_stamp:u64,pub tree_incarnation:u64,pub rect:')
if has_layout_epoch:
    ports=ports.replace('pub tree_incarnation:u64,rect:', 'pub tree_incarnation:u64,pub layout_epoch:u64,rect:')
    ports=ports.replace('pub tree_incarnation:u64,pub rect:', 'pub tree_incarnation:u64,pub layout_epoch:u64,pub rect:')
print('Mounted source witnesses: tree=',has_tree_witness,'layout epoch=',has_layout_epoch,'overlay route=',has_overlay_route,flush=True)
exact_camera='--camera' in sys.argv
exact_scope='--scope' in sys.argv or exact_camera
if exact_scope:
    from runpy import run_path
    with ZipFile(candidate) as archive:
        ports=run_path(str(ticket/'extend-canvas-producer-scope-fixture-dec13.py'))['with_scope'](ports,archive,member)
body+=ports
a=handoff.index('pub(super) fn original')
b=handoff.index('fn covers(',a)
body+='\nmod handoff {use super::*; use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetainedWorkOutcome,ValueError};\n'
body+='use semio_framework_job::receive_original_retained_work;\n'+handoff[a:b]
body+='''pub mod scene_prepare {
 use super::*;
 use crate::canvas_mounted_source_acquire::pointer::camera::CanvasMountedCameraSource;
 #[derive(Clone,Copy,Debug)]pub enum CanvasMountedScenePrepareStep{Pending,Ready,Stale,Refused}
 #[derive(Default)]pub struct CanvasMountedScenePrepare;
 impl CanvasMountedScenePrepare{
  pub fn advance_original_step(&mut self,_:CanvasMountedCameraSource<'_>,_:Rect,update:&mut Option<CanvasSceneUpdate>,hit:&mut Option<String>,_:&mut StepContext<'_>)
    ->Result<(CanvasMountedScenePrepareStep,bool),OriginalTurnFailure>{
   *update=Some(CanvasSceneUpdate);
   *hit=Some(String::from("host"));
   Ok((CanvasMountedScenePrepareStep::Ready,true))
  }
  pub fn terminal_is_empty(&self)->bool{true}
  pub fn close_original_step(&mut self,hit:&mut Option<String>,_:&mut StepContext<'_>)->Result<(bool,bool),OriginalTurnFailure>{
   hit.take();
   Ok((true,true))
  }
 }
}
}
'''
if exact_scope: body=body.replace('*update=Some(CanvasSceneUpdate);','*update=Some(CanvasSceneUpdate{viewport:Viewport});')
tests=(ticket/'check-canvas-mounted-producer-dec13.rs').read_text()+'\n'+(ticket/'check-canvas-mounted-producer-stale-dec13.rs').read_text()
if exact_camera:
    camera_fixture_body=body
    with ZipFile(candidate) as archive:
        body,tests=run_path(str(ticket/'extend-canvas-producer-camera-fixture-dec13.py'))['with_camera'](body,pointer,ticket,archive,member,tests)
    if '--handoff' in sys.argv:
        body=run_path(str(ticket/'extend-canvas-producer-handoff-fixture-dec13.py'))['with_handoff'](body,handoff,ticket)
if has_tree_witness:
    suffix=',source_stamp:17,tree_incarnation:41'+(',layout_epoch:53' if has_layout_epoch else '')
    body=re.sub(r'content_revision:(\d+)(?![\d:])',lambda match:'content_revision:'+match.group(1)+suffix,body)
    stale_original=(ticket/'check-canvas-mounted-producer-stale-dec13.rs').read_text()
    stale=stale_original
    stale=stale.replace('mounted_producer_retires_stale_viewer_without_publishing','mounted_producer_rejects_replaced_tree_with_same_node')
    stale=stale.replace('content_revision:slot.content_revision+1','tree_incarnation:slot.tree_incarnation+1')
    if exact_camera:
        import runpy
        with ZipFile(candidate) as archive:
            _,stale=runpy.run_path(str(ticket/'extend-canvas-producer-camera-fixture-dec13.py'))['with_camera'](camera_fixture_body,pointer,ticket,archive,member,stale)
    if has_layout_epoch:
        layout=stale_original.replace('mounted_producer_retires_stale_viewer_without_publishing','mounted_producer_rejects_republished_layout_with_same_node')
        layout=layout.replace('content_revision:slot.content_revision+1','layout_epoch:slot.layout_epoch+1')
        if exact_camera:
            import runpy
            with ZipFile(candidate) as archive:
                _,layout=runpy.run_path(str(ticket/'extend-canvas-producer-camera-fixture-dec13.py'))['with_camera'](camera_fixture_body,pointer,ticket,archive,member,layout)
        stale+='\n'+layout
    tests=re.sub(r'content_revision:(\d+)(?![\d:])',lambda match:'content_revision:'+match.group(1)+suffix,tests+stale)

if has_overlay_route:
    tests,count=re.subn(r'(producer\.prepare_original_step\([^\n]*),cx\)',r'\1,false,cx)',tests)
    assert count>0 and not re.search(r'producer\.prepare_original_step\([^\n]*,cx\)',tests.replace(',false,cx)',',done)'),re.M)
if '--large-viewer' in sys.argv and '--diagnose' in sys.argv:
    marker='impl CanvasMountedProducer {'
    assert producer.count(marker)>=1
    producer=producer.replace(marker,'''impl CanvasMountedProducer {
    pub fn fixture_phase_name(&self)->&'static str{match self.phase {Phase::Source=>"Source",Phase::Bridge=>"Bridge",Phase::Decode=>"Decode",Phase::Transfer=>"Transfer",Phase::RetireBridge=>"RetireBridge",Phase::Camera=>"Camera",Phase::Painter=>"Painter",Phase::Install=>"Install"}}
''',1)
    marker='    assert!(installed);'
    assert tests.count(marker)==1
    tests=tests.replace(marker,'''    if !installed {eprintln!("producer exhausted phase={} witness={} source_remaining={:?} fuel={} lifetime_fuel={:?}",producer.fixture_phase_name(),producer.progress_witness(),job.remaining_grant(),job.fuel_remaining(),job.lifetime_fuel_remaining());}
    assert!(installed);''',1)
body+='mod producer {\n'+producer+'\n}\n'
if '--large-viewer' in sys.argv:
    marker='CanvasSourceNativeStep::Refused=>Err(ValueError::invariant("mounted Canvas native source refused").into()),'
    if '--diagnose' in sys.argv:
        assert body.count(marker)==1
        body=body.replace(marker,'''CanvasSourceNativeStep::Refused=>{
                    eprintln!("native scope={:?}, action={:?}, recovery={:?}, grant={:?}, work={}, source_remaining={:?}, witness={}",
                        self.refusals.scope,self.refusals.action,self.refusals.recovery,cx.retained_grant(),
                        cx.fuel_remaining(),cx.original_source_total_grant(),self.witness);
                    Err(ValueError::invariant("mounted Canvas native source refused").into())
                },''')
    capture=out/'draw-wire-capture-dec13'
    layers=(capture/'layers-256.json').read_text()
    rasters=(capture/'rasters-256.json').read_text()
    extents=(len(json.loads(layers)),len(json.loads(rasters)))
    assert extents==(257,1)
    constants='const VIEWER_LAYERS:&str='+json.dumps(layers)+';const VIEWER_RASTER:&str='+json.dumps(rasters)+';'
    body,count=re.subn(r'^const VIEWER_LAYERS:.*$',lambda _:constants,body,flags=re.M)
    assert count==1
    stock_pattern=r'(?m)^const STOCK:RetainedCloneGrant=RetainedCloneGrant\{[^}]+\};$'
    stock_matches=list(re.finditer(stock_pattern,body))
    assert len(stock_matches)==1
    caller='Generation(9),STOCK,||Some(0),u64::MAX,1<<22)'
    assert body.count(caller)==1
    body=body.replace(caller,'Generation(9),STOCK,||Some(0),u64::MAX,1<<28)',1)
    tests=tests.replace('output.rasters),(2,1)', 'output.rasters),(257,1)').replace('painter.ops.len(),2)', 'painter.ops.len(),257)')
    for setting in sys.argv[1:]:
        if setting.startswith('--fixture-layer-batch='):
            batch=int(setting.split('=',1)[1])
            assert 0<batch<=64 and 'layer_batch:8' in body+tests
            body=body.replace('layer_batch:8',f'layer_batch:{batch}')
            tests=tests.replace('layer_batch:8',f'layer_batch:{batch}')
        if setting.startswith('--fixture-copy-mib='):
            mib=int(setting.split('=',1)[1])
            assert 0<mib<=4096
            matches=list(re.finditer(stock_pattern,body));assert len(matches)==1
            stock,changed=re.subn(r'(?<=maximum_copy_bytes:)[^,}]+',f'{mib}<<20',matches[0].group(0));assert changed==1
            body=body[:matches[0].start()]+stock+body[matches[0].end():]
    print('Large fixture STOCK:',re.search(stock_pattern,body).group(0),'fuel=1<<28',flush=True)
    marker='    assert!(installed);'
    assert tests.count(marker)==1
    tests=tests.replace(marker,marker+'\n    println!("Mounted source consumed {:?}, remaining {:?}, fuel {}, lifetime {:?}",job.cumulative_receipt(),job.remaining_grant(),job.fuel_remaining(),job.lifetime_fuel_remaining());',1)
    tests=tests.replace('0..10000','0..100000')
if '--paid-fixture-retire' in sys.argv:
    assert exact_camera and '--handoff' in sys.argv,'--paid-fixture-retire requires --camera --handoff'
    with ZipFile(candidate) as archive:
        source_retirement=member(archive,'🎨️scene-canvas2d/♻️source/🦀️.rs')
        layer_wire=member(archive,'✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')
    layer_fixture=(ticket/'canvas-layer-retirement-typed-gumball-dec13.rs').read_text().split('\n',1)[1]
    assert layer_fixture in layer_wire,'typed layer retirement fixture differs from selected candidate'
    body+='\nmod fixture_source_retirement {\n'+source_retirement+'\n}\n'+(ticket/'check-canvas-frame-grouped-fixture-dec13.rs').read_text()
    marker='''        }).unwrap();
    }
    let mut camera=output.camera.take().unwrap();'''
    assert tests.count(marker)==1
    tests=tests.replace(marker,'''        }).unwrap();
        fixture_retire_painter(&mut job,painter,&mut output.camera);
    }
    let mut camera=output.camera.take().unwrap();''',1)
    start=tests.index('        job.turn(STOCK,|cx|{',tests.index('let mut painter=output.held.take().unwrap();'))
    end=tests.index('        }).unwrap();',start)+len('        }).unwrap();')
    tests=tests[:start]+tests[end:]
    marker='    assert!(camera.next_close_demand().is_none());'
    assert tests.count(marker)==1
    tests=tests.replace(marker,marker+'\n    fixture_retire_handoff_port(&mut job,&mut output);',1)
body=body.replace('pub struct CanvasRasterRequests;impl CanvasRasterRequests{fn new(_:usize,_:usize)->Self{Self}}','')
anchor_trait='    fn close_step(&mut self, grant:RetainedCloneGrant)->(bool,RetainedCloneProgress);'
assert body.count(anchor_trait)==1
body=body.replace(anchor_trait,anchor_trait+"""
    fn close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>{let demand=self.next_close_demand();if !fixture_grant_covers(effect.grant(),demand)||!effect.performed(1)?{return Ok((false,Default::default()))}Ok(self.close_step(demand))}
""")
body+=(ticket/'check-canvas-frame-grouped-pieces-dec13.rs').read_text()
if '--paid-fixture-retire' in sys.argv:
    start=tests.index('    let mut camera=output.camera.take().unwrap();')
    end=tests.index('    assert!(producer.terminal_is_empty());',start)
    tests=tests[:start]+'    fixture_retire_handoff_port(&mut job,&mut output);\n'+tests[end:]
body+=tests
with TemporaryDirectory(prefix='fg-',dir=out) as folder:
    scratch=Path(folder)
    binary=scratch/('drive.exe' if sys.platform=='win32' else 'drive')
    rsp=scratch/'args.rsp'
    try:
        subprocess.run(ns['rust']+['--edition=2021','--crate-type=rlib','--crate-name','semio_framework_pack_json_core',
                       '-C','metadata=wgpurestartdec13','@'+str(ns['pack_rsp']),'-','-o',str(ns['library'])],
                       input=ns['root_source'],text=True,check=True)
        rsp.write_text('\n'.join(ns['paths'])+'\n')
        subprocess.run(ns['rust']+['--edition=2024','--test','-A','warnings',*(['--cfg','exact_scope'] if exact_scope else []),'@'+str(rsp),'-','-o',str(binary)],
                       input=body,text=True,check=True)
        result=subprocess.run([str(binary.resolve()),'--nocapture','mounted_producer'],text=True,capture_output=True)
        print(result.stdout,end='')
        print(result.stderr,end='',file=sys.stderr)
        result.check_returncode()
        if exact_camera:
            observed=tuple(map(float,re.search(r'Mounted camera ([0-9.]+) ([0-9.]+) ([0-9.]+)',result.stdout).groups()))
            with sqlite3.connect(':memory:') as sql:
                assert sql.execute('SELECT (10+40)/2.0,(20+70)/2.0,min((120-2*10)/30.0,(120-2*10)/50.0)').fetchone()==observed
            print('Mounted camera matched SQLite',sqlite3.sqlite_version)
    finally:
        for path in (ns['library'],ns['patched'],ns['pack_rsp']):path.unlink(missing_ok=True)
        ns['libdir'].rmdir()
