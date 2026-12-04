"""🧪 Compare live insertion overlay and pinned polling with independent XML."""
import ast,json,shutil,subprocess,sys,tempfile
from pathlib import Path
import xml.dom.minidom as xml

ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
module=next(repo.rglob("🧭️revision/🦀️.rs"))
source=module.read_text()
begin=source.rfind("#[derive",0,source.index("pub struct RevisionHashStream"))
end=source.rfind("#[derive",0,source.index("pub struct RevisionAddressCursor"))
revision=source[begin:end]
previous=ast.parse((ticket/"audit-xlsx-sparse-undo-revision.py").read_text())
selected=[]
for node in previous.body:
 if isinstance(node,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="support" for t in node.targets): selected.append(node)
 if isinstance(node,ast.FunctionDef) and node.name in ("word","field","header","document_subtree","revision_of","string","rust"): selected.append(node)
exec(compile(ast.Module(body=selected,type_ignores=[]),"<independent-oracle>","exec"))
scheduler=r"""
use std::{future::Future,sync::{Arc,Mutex},task::{Context,Poll,Waker}};
struct Source { root:XmlNode, inserted:XmlNode }
fn select(s:&Arc<Source>)->Option<(&XmlNode,&XmlNode)>{Some((&s.root,&s.inserted))}
fn run(source:&Arc<Source>,site:WorksheetChildInsertion,cut:Option<usize>,stale:bool,seed:RevisionHashStream)->Result<RevisionHashStream,&'static str>{
 let turns=Mutex::new(pinned::RevisionPollTurn::default());
 let live=std::sync::atomic::AtomicBool::new(true);
 let copy=Arc::clone(source);
 let mut worker=Box::pin(pinned::poll_original_insertion_revision_seeded_guarded(copy,select,[1usize],seed,&turns,|_|live.load(Ordering::Relaxed),site));
 fn send<T:Send>(_:&T){}send(&worker);
 let mut cx=Context::from_waker(Waker::noop());
 assert!(worker.as_mut().poll(&mut cx).is_pending());
 let mut retained=0usize;let mut ever_allocated=false;
 for n in 0..20000{
  if stale&&cut==Some(n){live.store(false,Ordering::Relaxed)}
  {let mut t=turns.lock().unwrap();t.funded=true;t.copy_bytes=if n==0{0}else{usize::MAX};t.capacity_bytes=usize::MAX;t.release_bytes=usize::MAX;t.cancel=!stale&&cut.is_some_and(|c|n>=c);}
  let state=worker.as_mut().poll(&mut cx);
  let t=turns.lock().unwrap();
  assert!(t.work<=1);if n==0{assert_eq!((t.work,t.copied,t.reserved),(0,0,0))}
  if let Some(size)=t.page_allocation{assert_eq!(size,t.reserved)}
  retained+=t.reserved;retained-=t.released;ever_allocated|=t.reserved>0;
  if let Poll::Ready((returned,path,result))=state{
   assert!(Arc::ptr_eq(&returned,source));assert_eq!(path,[1]);assert_eq!(retained,0);if cut.is_none(){assert!(ever_allocated)}return result
  }
 }
 panic!("pinned insertion did not finish")
}
"""
cases=json.loads((ticket/"xlsx-sparse-undo-revision-law.json").read_text())
nested="<x>"*40+"<f>1</f>"+"</x>"*40
cases.append({"id":"deep-staged-cell","removed":[1,0,0],"restoredXml":"<worksheet><!--head--><sheetData><row r=\"1\"/></sheetData></worksheet>","postXml":"<worksheet><!--head--><sheetData><row r=\"1\"><c r=\"A1\">"+nested+"</c></row></sheetData></worksheet>"})
tests=[]
for case in cases:
 post=xml.parseString(case["postXml"]).documentElement
 path=case["removed"]
 parent=post.childNodes[path[0]]
 if len(path)==3:
  parent=parent.childNodes[path[1]]
  site=f"WorksheetChildInsertion::Cell{{sheet_data:{path[0]},row:{path[1]},cell:{path[2]}}}"
 else: site=f"WorksheetChildInsertion::Row{{sheet_data:{path[0]},row:{path[1]}}}"
 inserted=parent.removeChild(parent.childNodes[path[-1]])
 before=xml.parseString(case["restoredXml"]).documentElement
 assert post.toxml()==before.toxml()
 expected=revision_of(xml.parseString(case["postXml"]).documentElement,path[0])
 tests.append(f'''{{
  let original={rust(before)};
  let inserted={rust(inserted)};
  let materialized={rust(xml.parseString(case["postXml"]).documentElement)};
  let baseline=ALLOCATIONS.load(Ordering::Relaxed);
  let view=WorksheetInsertionView::new(&original,&inserted,{site}).unwrap();
  assert_eq!(ALLOCATIONS.load(Ordering::Relaxed),baseline);
  let mut hash=RevisionHashStream::default();hash.append_address_in(&view,&[1]).unwrap();
  assert_eq!(hash.revision(),"{expected}");
  let mut cold=RevisionHashStream::default();cold.append_address_in(&MaterializedRevisionView::new(&materialized),&[1]).unwrap();assert_eq!(hash,cold);
  assert!(WorksheetInsertionView::new(&original,&inserted,WorksheetChildInsertion::Row{{sheet_data:1,row:usize::MAX}}).is_err());
  assert!(WorksheetInsertionView::new(&original,&original,WorksheetChildInsertion::Row{{sheet_data:1,row:0}}).is_err());
  let source=Arc::new(Source{{root:original,inserted}});
  assert_eq!(run(&source,{site},None,false,RevisionHashStream::default()),Ok(hash));
  let mut seed=RevisionHashStream::default();seed.advance(b"prefix",usize::MAX);let mut seeded=seed;seeded.append_address_in(&WorksheetInsertionView::new(&source.root,&source.inserted,{site}).unwrap(),&[1]).unwrap();assert_eq!(run(&source,{site},None,false,seed),Ok(seeded));
  for cut in 0..25{{assert_eq!(run(&source,{site},Some(cut),false,RevisionHashStream::default()),Err("revision cancelled"));assert_eq!(run(&source,{site},Some(cut),true,RevisionHashStream::default()),Err("revision source authority changed"));}}
 }}''')
 if case["id"]=="deep-staged-cell":
  tests[-1]=tests[-1][:-1]+f'for cut in [200,500]{{{{assert_eq!(run(&source,{site},Some(cut),false,RevisionHashStream::default()),Err("revision cancelled"));assert_eq!(run(&source,{site},Some(cut),true,RevisionHashStream::default()),Err("revision source authority changed"));}}}}}}'
modules={"stable":"🌿️stable-traversal/🦀️.rs","removal":"removal.rs","insertion":"insertion.rs","replacement":"replacement.rs","address":"🧭️stable-address/🦀️.rs","pages":"📚️frame-pages/🦀️.rs","pinned":"🧷️original-poll/🦀️.rs"}
includes="".join(f'#[path="{(module.parent/path).resolve()}"] mod {name};\n' for name,path in modules.items())
with tempfile.TemporaryDirectory(prefix="insertion-revision-",dir=ticket/"🗑️generated") as work:
 place=Path(work);code=place/"law.rs";exe=place/("law.exe" if sys.platform=="win32" else "law")
 code.write_text(support+revision+includes+"use removal::*;use insertion::*;use replacement::WorksheetCellReplacementView;\n"+scheduler+"fn main(){\n"+"\n".join(tests)+"\n}\n")
 subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(exe)],check=True,timeout=30)
 subprocess.run([str(exe)],check=True,timeout=20)
print(f"Verified {len(tests)} insertion overlays against independent minidom and {len(tests)*50+4} one-unit cancellation/staleness cuts.")
