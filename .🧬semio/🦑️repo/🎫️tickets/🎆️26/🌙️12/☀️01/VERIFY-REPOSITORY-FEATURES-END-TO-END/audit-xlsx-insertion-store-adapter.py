"""🧪 Exercise the actual Store adapter worker with a shaped source and independent XML."""
import ast,json,shutil,subprocess,sys,tempfile
from pathlib import Path
import xml.dom.minidom as xml
ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
module=next(repo.rglob("🧭️revision/🦀️.rs"));source=module.read_text()
begin=source.rfind("#[derive",0,source.index("pub struct RevisionHashStream"))
end=source.rfind("#[derive",0,source.index("pub struct RevisionAddressCursor"))
revision=source[begin:end]
previous=ast.parse((ticket/"audit-xlsx-sparse-undo-revision.py").read_text())
selected=[]
for node in previous.body:
 if isinstance(node,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="support" for t in node.targets):selected.append(node)
 if isinstance(node,ast.FunctionDef) and node.name in ("word","field","header","document_subtree","revision_of","string","rust"):selected.append(node)
exec(compile(ast.Module(body=selected,type_ignores=[]),"<independent-oracle>","exec"))
adapter=next(repo.rglob("🧵️retained-source/insertion-revision.rs")).read_text().replace("pub(super) async fn run", "async fn run").replace("pub(super) fn original_target", "fn original_target").replace("pub(super) fn assembly_location", "fn assembly_location")
start=adapter.index("/// 📥 Carries the remaining control")
end=adapter.index("/// 🧵 Runs only inside caller-funded stable future",start)
adapter=adapter[:start]+adapter[end:]
a=adapter.rfind("#[derive",0,adapter.index("pub struct InsertionRevisionTarget"))
b=adapter.index("impl InsertionRevisionTarget",a)
target=adapter[a:b]
a=adapter.index("struct InsertionOwners")
worker=adapter[a:adapter.index("#[path = \"insertion-future-birth.rs\"]",a)]
shape=r"""
use std::{future::{Future,poll_fn},mem::size_of,sync::{Arc,Mutex,atomic::AtomicBool},task::{Context,Poll,Waker}};
use pinned::{RevisionPollTurn,poll_original_insertion_revision_seeded_guarded};
type OriginalSourceBinding=u64;
struct Part { root:Option<XmlNode> }
struct XlsxSnapshot { xml_parts:Vec<Part> }
struct OriginalWorksheetRead { binding:u64,owner:Arc<XlsxSnapshot>,lease:(usize,u16,u64),live:Arc<AtomicBool> }
impl OriginalWorksheetRead {
 fn snapshot(&self)->&XlsxSnapshot {self.owner.as_ref()}
 fn current(&self)->bool {self.live.load(Ordering::Relaxed)}
 fn lease(&self)->Option<(usize,u16,u64)>{Some(self.lease)}
}
"""
worker=worker[:worker.index("impl InsertionRevisionOutput {")]+worker[worker.index("/// 🧵 Runs only"):]
worker=worker.replace(".document.root.as_ref()",".root.as_ref()")
scheduler=r"""
fn run_case(root:XmlNode,node:XmlNode,site:WorksheetChildInsertion,expected:&str,cut:Option<usize>,stale:bool,late:bool,bad_kind:bool){
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{root:Some(root)}]});
 let live=Arc::new(AtomicBool::new(true));let lease=(23,4,91);
 let read=OriginalWorksheetRead{binding:9,owner:Arc::clone(&owner),lease,live:Arc::clone(&live)};
 let target=InsertionRevisionTarget{binding:9,lease,generation:7,revision:[8;32],owner:Arc::as_ptr(&owner) as usize,part:0,path:[1],insertion:site,settled:true};
 let expected_node=node.clone();let node=Box::new(Some(node));let node_ptr=std::ptr::from_ref(node.as_ref());let inner_ptr=std::ptr::from_ref(node.as_ref().as_ref().unwrap());
 let control=Arc::new(Mutex::new(RevisionPollTurn::default()));let control_ptr=Arc::as_ptr(&control);
 let mut future=Box::pin(run(target,read,node,Arc::clone(&control)));
 fn send<T:Send>(_:&T){}send(&future);
 assert!(future_layout().size()>0);
 let mut cx=Context::from_waker(Waker::noop());assert!(future.as_mut().poll(&mut cx).is_pending());
 let mut retained=0usize;let mut denied_return=false;
 for n in 0..20000{
  let returning=control.lock().unwrap().return_copy_bytes;
  if returning>0&&!denied_return{
   {let mut t=control.lock().unwrap();t.funded=true;t.copy_bytes=0;t.capacity_bytes=usize::MAX;t.release_bytes=usize::MAX;}
   assert!(future.as_mut().poll(&mut cx).is_pending());let t=control.lock().unwrap();assert_eq!((t.work,t.copied,t.reserved,t.released),(0,0,0,0));drop(t);denied_return=true;
   if late&&stale{live.store(false,Ordering::Relaxed)}
  }
  if stale&&cut==Some(n){live.store(false,Ordering::Relaxed)}
  {let mut t=control.lock().unwrap();t.funded=true;t.copy_bytes=if n==0{0}else{usize::MAX};t.capacity_bytes=usize::MAX;t.release_bytes=usize::MAX;t.cancel=!stale&&(cut.is_some_and(|c|n>=c)||late&&denied_return);}
  let state=future.as_mut().poll(&mut cx);let t=control.lock().unwrap();assert!(t.work<=1);if n==0{assert_eq!((t.work,t.copied,t.reserved),(0,0,0))}
  retained+=t.reserved;retained-=t.released;
  if let Poll::Ready(output)=state{let(returned_target,returned_read,returned_node,returned_control,result)=output.parts;
   assert_eq!(returned_target.lease,lease);assert!(Arc::ptr_eq(&returned_read.owner,&owner));assert_eq!(returned_read.binding,9);
   assert_eq!(std::ptr::from_ref(returned_node.as_ref()),node_ptr);assert_eq!(std::ptr::from_ref(returned_node.as_ref().as_ref().unwrap()),inner_ptr);assert_eq!(returned_node.as_ref().as_ref().unwrap(),&expected_node);assert_eq!(Arc::as_ptr(&returned_control),control_ptr);assert_eq!(retained,0);
   assert!(denied_return);
   if bad_kind{assert_eq!(result.unwrap_err(),"revision root missing")}else if cut.is_none()&&!late{assert_eq!(result.unwrap().revision(),expected)}else{assert_eq!(result.unwrap_err(),if stale{"revision source authority changed"}else{"revision cancelled"})}
   return
  }
 }
 panic!("adapter did not return original owners")
}
"""
tests=[]
for case in json.loads((ticket/"xlsx-sparse-undo-revision-law.json").read_text()):
 post=xml.parseString(case["postXml"]).documentElement;path=case["removed"];parent=post.childNodes[path[0]]
 if len(path)==3:
  parent=parent.childNodes[path[1]];site=f"WorksheetChildInsertion::Cell{{sheet_data:{path[0]},row:{path[1]},cell:{path[2]}}}"
 else:site=f"WorksheetChildInsertion::Row{{sheet_data:{path[0]},row:{path[1]}}}"
 node=parent.removeChild(parent.childNodes[path[-1]])
 before=xml.parseString(case["restoredXml"]).documentElement;assert post.toxml()==before.toxml()
 expected=revision_of(xml.parseString(case["postXml"]).documentElement,path[0])
 tests.append(f'''{{
  run_case({rust(before)},{rust(node)},{site},"{expected}",None,false,false,false);
  run_case({rust(before)},element("c",&[],vec![]),WorksheetChildInsertion::Row{{sheet_data:1,row:0}},"",None,false,false,true);
  run_case({rust(before)},{rust(node)},{site},"{expected}",None,true,true,false);
  run_case({rust(before)},{rust(node)},{site},"{expected}",None,false,true,false);
  for cut in 0..25{{run_case({rust(before)},{rust(node)},{site},"{expected}",Some(cut),false,false,false);run_case({rust(before)},{rust(node)},{site},"{expected}",Some(cut),true,false,false);}}
 }}''')
modules={"stable":"🌿️stable-traversal/🦀️.rs","removal":"removal.rs","insertion":"insertion.rs","address":"🧭️stable-address/🦀️.rs","pages":"📚️frame-pages/🦀️.rs","pinned":"🧷️original-poll/🦀️.rs"}
includes="".join(f'#[path="{(module.parent/path).resolve()}"] mod {name};\n' for name,path in modules.items())
with tempfile.TemporaryDirectory(prefix="insertion-store-",dir=ticket/"🗑️generated") as work:
 place=Path(work);code=place/"law.rs";exe=place/("law.exe" if sys.platform=="win32" else "law")
 code.write_text(support+revision+includes+"use removal::*;use insertion::*;\n"+shape+target+worker+scheduler+"fn main(){\n"+"\n".join(tests)+"\n}\n")
 subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(exe)],check=True,timeout=30)
 subprocess.run([str(exe)],check=True,timeout=20)
print(f"Verified actual owned adapter with shaped Store read on {len(tests)} independent XML cases and {len(tests)*50} cancel/stale cuts.")
