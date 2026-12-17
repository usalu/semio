from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated'
with ZipFile(out/'wgpu-canvas-paid-painter-assembly-dec13.zip') as z:
    source=z.read(next(n for n in z.namelist() if n.endswith('🔷️shape-fills-and-render/🦀️.rs'))).decode()
start=source.index('    pub fn assemble_original(');end=source.index('    /// 🧩 Paints',start);method=source[start:end]
with sqlite3.connect(':memory:') as db:assert db.execute('select ? = ? and ? = ?', (2,2,1,1)).fetchone()[0]==1
rust='''use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,RetainedCloneGrant,receive_original_retained_work};
use semio_framework_value::{ValueError,RetainedCloneStep,RetainedWorkOutcome};
#[derive(Clone,Copy)] struct Viewport; #[derive(Clone,Copy)] struct Rect; type CanvasLayer=u8;
mod compact_scope_buffer {pub struct CanvasCompactScopeBuffer(pub usize);impl CanvasCompactScopeBuffer{pub fn matches_input(&self,layers:&[u8])->bool{self.0==layers.as_ptr() as usize}}}
struct CanvasRasterRequests;impl CanvasRasterRequests{fn new(_:usize,_:usize)->Self{Self}}
struct CanvasGroupPainter {layers:Vec<CanvasLayer>,ops:compact_scope_buffer::CanvasCompactScopeBuffer,sources:Vec<(String,String)>}
impl CanvasGroupPainter {fn new(layers:Vec<CanvasLayer>,ops:compact_scope_buffer::CanvasCompactScopeBuffer,sources:Vec<(String,String)>,_:CanvasRasterRequests,_:Viewport,_:Rect,_:usize,_:usize,_:bool,_:bool,_:bool)->Self{Self{layers,ops,sources}}
''' + method + '''}
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:100000,maximum_capacity_bytes:100000,maximum_release_bytes:100000,maximum_depth:128};
#[test] fn paid_transfer_preserves_owners_on_denial_and_wrong_binding(){let mut job=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);
 let layers=vec![1,2];let ptr=layers.as_ptr() as usize;let mut scoped=Some((layers,compact_scope_buffer::CanvasCompactScopeBuffer(0)));let mut sources=Some(vec![("asset".into(),"source".into())]);let mut target=None;let denied=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasGroupPainter::assemble_original(&mut scoped,&mut sources,&mut target,Viewport,Rect,8,8,8,8,false,false,false,e))?.unwrap();assert!(result.is_err());assert_eq!(work,0);Ok(())}).unwrap();assert!(scoped.is_some()&&sources.is_some()&&target.is_none());scoped.as_mut().unwrap().1.0=ptr;
 job.turn(denied,|cx|{let(result,work)=cx.with_original_effect(denied,|_,e|CanvasGroupPainter::assemble_original(&mut scoped,&mut sources,&mut target,Viewport,Rect,8,8,8,8,false,false,false,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();assert_eq!(scoped.as_ref().unwrap().0.as_ptr() as usize,ptr);assert!(sources.is_some()&&target.is_none());
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasGroupPainter::assemble_original(&mut scoped,&mut sources,&mut target,Viewport,Rect,8,8,8,8,false,false,false,e))?.unwrap();let p=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(())}).unwrap();assert!(scoped.is_none()&&sources.is_none());let painter=target.take().unwrap();assert_eq!(painter.layers.as_ptr() as usize,ptr);assert_eq!(painter.sources.len(),1);drop(painter);job.retire(STOCK);}
'''
cache=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve();paths=[]
for d in sorted(cache.glob('*/*/out')):
    if d.is_dir():paths+=['-L','dependency='+str(d)]
for name,h in [('job','f407eafd877c74fe'),('value','c2fd20ac28986b25')]:
    crate='semio_framework_'+name
    for ext in ('.rmeta','.rlib'):paths+=['--extern',crate+'='+str(cache/('semio-framework-'+name)/h/'out'/('lib'+crate+'-'+h+ext))]
binary=out/('paid-painter.exe' if sys.platform=='win32' else 'paid-painter')
rsp=out/'paid-painter.rsp'
try:
    rsp.write_text('\n'.join(paths)+'\n')
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','@'+str(rsp),'-o',str(binary)],input=rust,text=True,check=True)
    subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
finally:binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
print('SQLite',sqlite3.sqlite_version,'matched bound-scope fixture')
