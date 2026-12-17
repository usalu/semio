from pathlib import Path
import hashlib, os, subprocess, sys, zipfile
ticket = Path(sys.argv[1]).resolve()
generated = ticket / '🗑️generated'
ram = Path('/Volumes/draw-trace-walk-owned')
assert ram.is_mount()
base = Path.cwd()
with zipfile.ZipFile(generated/'hidden-trace-prep-nested-proof.zip') as archive:
    driver = archive.read('run-nested.py').decode()
setup = driver.split("patch=(g/", 1)[0].split("from pathlib", 1)[1]
scope = {}
exec("from pathlib"+setup, scope)
raw = driver.split("src=r'''", 1)[1].split("'''.replace", 1)[0]
raw = raw.replace("WRAPPER", "")
setup_start = raw.index(' let rows:Vec<Value>')
setup_end = raw.index('let source=Scoped', setup_start)
head = raw[:raw.index('#[test]')].replace('use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot,DrawingLayerNode};','use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot,layer_base};').replace('use semio_framework_value::{paged::Utf8Text,retained_clone::RetainedCloneGrant};','use semio_framework_value::retained_clone::RetainedCloneGrant;')
test = r"""
#[test]
fn actual_walk_and_roster() {
FIXTURE_SETUP
 let mut funds=wallet();
 let mut walk=preorder::AuthoredPreorder::default();
 let mut visits=Vec::new();
 let mut ends=Vec::new();
 for _ in 0..100 {
   match funds.turn_effect(7, |work,effect| { let (turn,progress)=walk.step(&doc,effect).unwrap(); work.consume_child(progress).unwrap(); turn }) {
    preorder::WalkTurn::Pending=>(),
    preorder::WalkTurn::Node{ordinal,parent,sibling,visible,node}=>{
     let id=layer_base(node).id.to_string();
     visits.push((ordinal,parent,sibling,visible,id));
    }
    preorder::WalkTurn::CloseGroup{ordinal,subtree_end}=>ends.push((ordinal,subtree_end)),
    preorder::WalkTurn::Complete=>break,
   }
 }
 assert_eq!(ends,[(1,3),(0,5)]);
 assert_eq!(visits.iter().map(|(i,p,s,v,id)|(*i,*p,*s,*v,id.as_str())).collect::<Vec<_>>(),[
  (0,None,0,true,"outer"),(1,Some(0),0,true,"inner"),(2,Some(1),0,false,"traced"),
  (3,Some(0),1,false,"unrelated-hidden"),(4,Some(0),2,false,"hidden-image"),
  (5,None,1,false,"cut"),(6,None,2,true,"result"),
 ]);
 let mut scope=roster::SelectedRasterScope::default();
 for (ordinal,end) in [5,3,3,4,5,6,7].into_iter().enumerate() {
  let packed=(end<<1)|u32::from(ordinal==2);
  let mut appended=false;
  for _ in 0..64 {
   if funds.turn_effect(7,|work,effect| { let (appended,progress)=scope.push_node(packed,effect).unwrap(); work.consume_child(progress).unwrap(); appended }) { appended=true; break }
  }
  assert!(appended);
  assert_eq!(scope.node(ordinal).unwrap().subtree_end,end as usize);
  assert_eq!(scope.node(ordinal).unwrap().keep_trace,ordinal==2);
 }
 assert!(scope.node(7).is_none());
 funds.close_owned(scope);
}
""".replace('FIXTURE_SETUP',raw[setup_start:setup_end])
paths = ''.join(f'#[path="{generated/("trace-raster-"+module+".rs")}"] mod {name};\n' for module,name in [('preorder','preorder'),('scope-owner','roster')])
adapter = r"""
extern crate self as semio_s_artifact_draw_drawing_scene;
mod preparation {
 pub struct ScopedRasterNode { pub subtree_end:usize,pub keep_trace:bool }
 pub trait DrawingSceneSource {
  fn root(&self,index:usize)->Option<&semio_s_artifact_draw_drawing_model::DrawingLayerNode>;
  fn root_visible(&self,_index:usize)->bool{true}
 }
 impl DrawingSceneSource for semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot {
  fn root(&self,index:usize)->Option<&semio_s_artifact_draw_drawing_model::DrawingLayerNode>{self.layers.get(index)}
 }
}
"""
source = adapter + paths + head + test
args = []
rsp = (generated/'draw-worker-real.rsp').read_text().splitlines()
for index,line in enumerate(rsp):
    if line == '-L':
        args.extend(('-L', rsp[index+1]))
    if line.startswith(('semio_framework_value=','semio_s_artifact_draw_drawing_model=')):
        args.extend(('--extern',line,'--extern',line.replace('.rmeta','.rlib')))
cached = base/'.cache/b/r/m/u/l/p43afb/debug/build'
for name,file in [
    ('semio_framework_trace','semio-framework-trace/0837645e44d337b3/out/libsemio_framework_trace-0837645e44d337b3.rlib'),
    ('serde_json','serde_json/f02f1cc8e28e2438/out/libserde_json-f02f1cc8e28e2438.rlib'),
]:
    library = cached/file
    args.extend(('--extern',f'{name}={library.with_suffix(".rmeta")}', '--extern',f'{name}={library}'))
(ram/'hidden-trace-real-deps.rsp').write_text('\n'.join(args)+'\n')
for marker, name in [('WALLET','wallet'),('FIXTURE','fixture'),('STOCK','stock')]:
    source = source.replace(marker,str(scope[name]))
print('exact test', hashlib.sha256(source.encode()).hexdigest(), flush=True)
binary = ram/'trace-raster-walk-owner-smoke'
rust = base/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
cmd = [str(rust),'--edition=2024','--test','-','-A','warnings','-C','debuginfo=0','-o',str(binary),'@'+str(ram/'hidden-trace-real-deps.rsp')]
subprocess.run(cmd,input=source,text=True,check=True,env={**os.environ,'TMPDIR':str(ram)})
subprocess.run([str(binary),'--nocapture'],check=True)
