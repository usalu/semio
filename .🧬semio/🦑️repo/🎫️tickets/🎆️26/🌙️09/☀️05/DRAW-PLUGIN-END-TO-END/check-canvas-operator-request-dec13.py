from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-operator-request-dec13.zip') as archive:
    source=archive.read(next(n for n in archive.namelist() if n.endswith('🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs'))).decode()
helper=(ticket/'canvas-operator-limits-dec13.rs').read_text()
assert source.endswith(helper)
start=source.index('        #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]\n        if cursor.phase == ShellChromeFramePhase::MainWindow')
end=source.index('        self.opening.advance_icon_export(cx)?;',start)
branch=source[start:end]
assert 'request_canvas_producer_original_step(&mut incoming, cx)?' in branch
assert 'certified_canvas_settings(_child:' in helper and '>{None}' in helper
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
rust='''
mod semio_framework_job {
 #[derive(Clone,Copy)]pub struct RetainedCloneGrant {pub maximum_items:usize,pub maximum_capacity_bytes:usize,pub maximum_copy_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
}
mod semio_renderer_wgpu_ui_engine {pub mod scene_interaction {
 #[derive(Clone,Copy)]pub struct CanvasMountedPainterSettings {pub bounds:u8,pub group_depth:usize,pub item_limit:usize,pub byte_limit:usize,pub raster_request_limit:usize,pub raster_source_byte_limit:usize,pub overlay:bool,pub checkerboard:bool,pub empty:bool}
 #[derive(Default)]pub struct Demand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
 pub struct CanvasMountedProducerLimits{pub source_bytes:usize,pub layers:usize,pub rasters:usize,pub parse_depth:u8,pub native_demand:Demand,pub native_work:u64,pub layer_batch:usize,pub painter:CanvasMountedPainterSettings}
}}
use semio_framework_job::RetainedCloneGrant;
use semio_renderer_wgpu_ui_engine::scene_interaction::{CanvasMountedPainterSettings,CanvasMountedProducerLimits};
struct ShellChromeChildCursor{phase:u16,calls:u32}
impl ShellChromeChildCursor {fn request_canvas_producer_original_step(&mut self,_:&mut Option<CanvasMountedProducerLimits>,_:&mut Cx)->Result<bool,()>{self.calls+=1;Ok(true)}}
#[derive(PartialEq)]enum ShellChromeFramePhase{MainWindow}
struct Cursor{phase:ShellChromeFramePhase,child:ShellChromeChildCursor}
struct Cx{grant:RetainedCloneGrant,work:u64}
impl Cx{fn retained_grant(&self)->RetainedCloneGrant{self.grant}fn fuel_remaining(&self)->u64{self.work}}
''' + helper + '''
fn actual_guarded_call(cursor:&mut Cursor,cx:&mut Cx)->Result<bool,()>{
''' + branch + '''
 Ok(true)
}
fn painter()->CanvasMountedPainterSettings{CanvasMountedPainterSettings{bounds:7,group_depth:9,item_limit:9999,byte_limit:9999,raster_request_limit:9999,raster_source_byte_limit:9999,overlay:true,checkerboard:true,empty:false}}
#[test]fn exact_bounded_policy_preserves_settings_and_never_activates_without_certificate(){
 let grant=RetainedCloneGrant{maximum_items:20,maximum_capacity_bytes:1000,maximum_copy_bytes:800,maximum_release_bytes:900,maximum_depth:7};
 let p=bounded_canvas_operator_limits(grant,500,painter()).unwrap();assert_eq!((p.source_bytes,p.layers,p.rasters,p.parse_depth,p.native_work,p.layer_batch),(800,20,20,7,500,8));assert_eq!((p.painter.group_depth,p.painter.item_limit,p.painter.byte_limit,p.painter.raster_source_byte_limit),(4,20,800,800));assert!(p.painter.overlay&&p.painter.checkerboard&&!p.painter.empty);assert_eq!(p.painter.bounds,7);assert_eq!((p.native_demand.copy_bytes,p.native_demand.capacity_bytes,p.native_demand.release_bytes,p.native_demand.depth),(800,0,900,7));
 let mut cursor=Cursor{phase:ShellChromeFramePhase::MainWindow,child:ShellChromeChildCursor{phase:4,calls:0}};let mut cx=Cx{grant,work:500};assert!(actual_guarded_call(&mut cursor,&mut cx).unwrap());assert_eq!(cursor.child.calls,0);assert!(certified_canvas_settings(&cursor.child).is_none());
 let mut zero=grant;zero.maximum_release_bytes=0;assert!(bounded_canvas_operator_limits(zero,500,painter()).is_none());assert!(bounded_canvas_operator_limits(grant,0,painter()).is_none());
}
'''
binary=ticket/'🗑️generated'/('operator-request.exe' if sys.platform=='win32' else 'operator-request')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)],input=rust,text=True,check=True)
    subprocess.run([str(binary.resolve())],check=True)
finally:binary.unlink(missing_ok=True)
with sqlite3.connect(':memory:') as db:
    for items in (1,20,9000):
        for copy in (1,800,32*1024*1024):
            for capacity in (1,1000,20*1024*1024):
                for depth in (1,7,200):
                    result=(min(items,4096),min(copy,capacity,16*1024*1024),min(depth,128))
                    assert db.execute('select min(?,4096),min(?,?,?),min(?,128)',(items,copy,capacity,16*1024*1024,depth)).fetchone()==result
print('SQLite',sqlite3.sqlite_version,'matched bounded operator ceilings')
