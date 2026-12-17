"""🧪 Exercise the exact staged mounted pointer owner with the native original Job fixture."""
from pathlib import Path
from zipfile import ZipFile
import subprocess,sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
input_script=(ticket/'check-canvas-mounted-source-acquire-dec13.py').read_text()
stub=input_script.split("stub='''",1)[1].split("'''",1)[0].replace('pub canvas_2d:', 'pub host_id:String,pub surface_id:String,pub canvas_2d:').replace('pub node:NodeId,pub document_id:', "pub key:&'a crate::tree::NodeKey,pub node:NodeId,pub document_id:")
stub+= """
extern crate self as semio_renderer_wgpu_contracts;
extern crate self as semio_ui_retained_tree;
pub mod tree{#[derive(Debug,PartialEq,Eq)]pub enum NodeKey{Explicit(String),Positional(u32,u32)}}
pub const SCENE_SURFACE_ID_BYTE_CAPACITY:usize=256;
pub struct ScenePointerTarget{pub document_id:UiNodeId,pub host_id:String,pub window_id:String,pub surface_id:String,pub kind:ui::SurfaceKind,pub node:NodeId,pub key:tree::NodeKey,pub window_generation:u64,pub component_generation:u64}
"""
with ZipFile(out/'wgpu-canvas-mounted-pointer-prepare-dec13.zip') as archive:
    parent,=(name for name in archive.namelist() if name.endswith('📥️source-acquire/🦀️.rs'))
    pointer,=(name for name in archive.namelist() if name.endswith('🪪️pointer/🦀️.rs'))
    source=archive.read(parent).decode().split('#[path = "🪪️pointer/🦀️.rs"]',1)[0]
    source=stub+'\nmod acquire {\n'+source
retirement='--with-retirement' in sys.argv
archive_name='wgpu-canvas-pointer-parts-close-dec13.zip' if retirement else 'wgpu-canvas-mounted-pointer-prepare-dec13.zip'
with ZipFile(out/archive_name) as archive:
    pointer,=(name for name in archive.namelist() if name.endswith('🪪️pointer/🦀️.rs') and 'source-acquire' in name)
    body=archive.read(pointer).decode().replace('#[path = "📷️camera/🦀️.rs"]\npub mod camera;', '')
source+='\npub mod pointer {\n'+body+'\n}}\n'
source+=(ticket/'check-canvas-mounted-pointer-prepare-dec13.rs').read_text()
cache=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve()
paths=[]
for directory in sorted(cache.glob('*/*/out')):
    if directory.is_dir():
        paths+=['-L','dependency='+str(directory)]
for name,hash in [('job','f407eafd877c74fe'),('value','c2fd20ac28986b25')]:
    crate='semio_framework_'+name
    for ext in ('.rmeta','.rlib'):
        paths+=['--extern',crate+'='+str(cache/('semio-framework-'+name)/hash/'out'/('lib'+crate+'-'+hash+ext))]
stem='mounted-pointer-retirement' if retirement else 'mounted-pointer'
binary=out/(stem+('.exe' if sys.platform=='win32' else ''))
rsp=out/(stem+'.rsp')
try:
    rsp.write_text('\n'.join(paths)+'\n')
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code',*(['--cfg','mounted_pointer_retirement'] if retirement else []),'@'+str(rsp),'-','-o',str(binary)],input=source,text=True,check=True)
    subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
finally:
    binary.unlink(missing_ok=True)
    rsp.unlink(missing_ok=True)
