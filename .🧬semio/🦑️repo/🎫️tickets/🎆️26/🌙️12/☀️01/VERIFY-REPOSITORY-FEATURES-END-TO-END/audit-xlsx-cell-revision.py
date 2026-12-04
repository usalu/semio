"""🧪 Exercise actual staged cell-path hashing with independent XML framing."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile,xml.dom.minidom as xml
ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/"audit-xlsx-insertion-birth-driver.py"))
case=__import__("json").loads((ticket/"xlsx-sparse-undo-revision-law.json").read_text())[0]
root=xml.parseString(case["postXml"]).documentElement
node=root;binary=b""
for index in case["removed"]:
 binary+=prior["header"](node)+prior["word"](index)+b"".join(map(prior["header"],node.childNodes));node=node.childNodes[index]
binary+=prior["document_subtree"](node)
h=0xcbf29ce484222325
for byte in binary:h=((h^byte)*0x100000001b3)&((1<<64)-1)
expected=f"{h:016x}"
source=next(prior["repo"].rglob("🧮️reference-work/cell-revision.rs")).read_text()
source=source[source.index("/// 🧷 Retains immutable"):]
source=source.replace('#[path = "cell-birth.rs"]\npub mod birth;','').replace('#[path = "cell-driver.rs"]\npub mod driver;','')

source=source.replace("semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XlsxWorksheetAddress","XlsxWorksheetAddress")
source="mod cell_revision {use super::*;"+source+"}"
fake=r"""
struct XlsxWorksheetAddress{part_path:String,namespace_uri:String}
struct NumericPreview{preview:ArrayCreationPreview}struct ArrayCreationPreview{worksheet:XlsxWorksheetAddress}
impl ArrayCreationPreview{fn inverse_source(&self,_:&XlsxSnapshot)->Result<(&XlsxWorksheetAddress,(u32,u32,u32,u32)),&'static str>{Ok((&self.worksheet,(2,1,2,1)))}}
impl NumericPreview{fn original_creation_preview(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&StepContext)->Result<&ArrayCreationPreview,ValueError>{Ok(&self.preview)}}
struct InverseAddressCheck;struct ArrayAnchorInverseOwners;struct ProvedArrayInverse(bool);
impl ProvedArrayInverse{fn authenticate(&self,_:&InverseAddressCheck,_:&InsertionRevisionOutput,_:&ArrayCreationPreview,_:&ArrayAnchorInverseOwners,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&StepContext)->Result<bool,ValueError>{Ok(self.0)}}
struct Coordinates;impl Coordinates{fn reference(&self)->&str{"B2"}}
struct SingletonDestination{sheet_data:usize,row:Option<usize>,child:usize,coordinates:Coordinates,worksheet:usize,formula:(usize,usize)}
impl SingletonDestination{fn matches(&self,r:&OriginalWorksheetRead,g:u64,v:[u8;32],o:&Arc<XlsxSnapshot>,_:&NumericPreview,c:&StepContext)->bool{r.matches_turn(c)&&r.matches(g,v,o)}}
"""
test=r"""
if mode==0 {
 let preview=NumericPreview{preview:ArrayCreationPreview{worksheet:XlsxWorksheetAddress{part_path:"xl/worksheets/sheet1.xml".into(),namespace_uri:"http://schemas.openxmlformats.org/spreadsheetml/2006/main".into()}}};let addresses=InverseAddressCheck;let authored=ProvedArrayInverse(true);let owners=ArrayAnchorInverseOwners;let witness=SingletonDestination{sheet_data:1,row:Some(0),child:1,coordinates:Coordinates,worksheet:std::ptr::from_ref(&preview.preview.worksheet) as usize,formula:proof.staged_formula_identity(7,[8;32],&owner,&cx(usize::MAX,0,0,false)).unwrap()};
 let mut unverified=None;assert!(cell_revision::CellRevisionInput::receive(proof,&witness,&preview,&owner,&addresses,&ProvedArrayInverse(false),&owners,7,[8;32],&mut unverified,&mut cx(usize::MAX,0,0,false)).is_err());let foreign_formula=SingletonDestination{sheet_data:1,row:Some(0),child:1,coordinates:Coordinates,worksheet:std::ptr::from_ref(&preview.preview.worksheet) as usize,formula:(0,0)};let mut foreign_input=None;assert!(cell_revision::CellRevisionInput::receive(proof,&foreign_formula,&preview,&owner,&addresses,&authored,&owners,7,[8;32],&mut foreign_input,&mut cx(usize::MAX,0,0,false)).is_err());
 let mut input=None;let mut short=cx(0,0,0,false);assert!(!cell_revision::CellRevisionInput::receive(proof,&witness,&preview,&owner,&addresses,&authored,&owners,7,[8;32],&mut input,&mut short).unwrap());
 assert!(cell_revision::CellRevisionInput::receive(proof,&witness,&preview,&owner,&addresses,&authored,&owners,7,[8;32],&mut input,&mut cx(usize::MAX,0,0,false)).unwrap());
 assert_eq!(input.as_ref().unwrap().path(),[1,0,1]);assert!(cell_revision::future_layout().size()>0);
 let control=Arc::new(Mutex::new(RevisionPollTurn::default()));let mut future=Box::pin(cell_revision::run(input.take().unwrap(),Arc::clone(&control)));let mut poll=Context::from_waker(Waker::noop());assert!(future.as_mut().poll(&mut poll).is_pending());let mut retained=0usize;let mut done=None;
 for _ in 0..20000{
  {let mut t=control.lock().unwrap();t.funded=true;t.copy_bytes=usize::MAX;t.capacity_bytes=usize::MAX;t.release_bytes=usize::MAX;}
  let state=future.as_mut().poll(&mut poll);let t=control.lock().unwrap();assert!(t.work<=1);retained+=t.reserved;retained-=t.released;drop(t);
  if let Poll::Ready(value)=state{done=Some(value);break}
 }
 drop(future);let returned=done.expect("cell revision finished");assert!(Arc::ptr_eq(&returned.control,&control));let mut output=Some(returned.proof);output.as_mut().unwrap().published=true;assert_eq!(retained,0);
 let (hash,path)=output.as_ref().unwrap().authenticate(&cx(usize::MAX,0,0,false)).unwrap();assert_eq!(path,[1,0,1]);assert_eq!(hash.revision(),"CELL_EXPECTED");
 assert!(cell_revision::CellRevisionOutput::close(&mut output,&mut cx(usize::MAX,0,0,true)).unwrap());
 let wrong=SingletonDestination{sheet_data:1,row:Some(0),child:2,coordinates:Coordinates,worksheet:std::ptr::from_ref(&preview.preview.worksheet) as usize,formula:proof.staged_formula_identity(7,[8;32],&owner,&cx(usize::MAX,0,0,false)).unwrap()};let mut invalid=None;assert!(cell_revision::CellRevisionInput::receive(proof,&wrong,&preview,&owner,&addresses,&authored,&owners,7,[8;32],&mut invalid,&mut cx(usize::MAX,0,0,false)).is_err());assert!(invalid.is_none());
 live.store(false,Ordering::Relaxed);assert!(cell_revision::CellRevisionInput::receive(proof,&witness,&preview,&owner,&addresses,&authored,&owners,7,[8;32],&mut invalid,&mut cx(usize::MAX,0,0,false)).is_err());live.store(true,Ordering::Relaxed);
 for cut in [0,1,7,30,100]{
  let mut input=None;assert!(cell_revision::CellRevisionInput::receive(proof,&witness,&preview,&owner,&addresses,&authored,&owners,7,[8;32],&mut input,&mut cx(usize::MAX,0,0,false)).unwrap());
  let control=Arc::new(Mutex::new(RevisionPollTurn::default()));let mut future=Box::pin(cell_revision::run(input.take().unwrap(),Arc::clone(&control)));let mut poll=Context::from_waker(Waker::noop());assert!(future.as_mut().poll(&mut poll).is_pending());let mut retained=0usize;let mut done=None;
  for n in 0..20000{
   {let mut t=control.lock().unwrap();t.funded=true;t.copy_bytes=usize::MAX;t.capacity_bytes=usize::MAX;t.release_bytes=usize::MAX;t.cancel=n>=cut;}
   let state=future.as_mut().poll(&mut poll);let t=control.lock().unwrap();assert!(t.work<=1);retained+=t.reserved;retained-=t.released;drop(t);if let Poll::Ready(value)=state{done=Some(value);break}
  }
  drop(future);let returned=done.expect("canceled cell revision returned");assert!(Arc::ptr_eq(&returned.control,&control));let mut output=Some(returned.proof);assert_eq!(retained,0);assert!(output.as_ref().unwrap().authenticate(&cx(usize::MAX,0,0,false)).is_err());assert!(cell_revision::CellRevisionOutput::close(&mut output,&mut cx(usize::MAX,0,0,true)).unwrap());
 }

}
"""
test=test.replace("CELL_EXPECTED",expected)
main=prior["main"];needle="let(_,returned,node,returned_control,result_value)=&proof.parts;";assert main.count(needle)==1;main=main.replace(needle,test+needle)
text=prior["code_text"];assert text.endswith(prior["main"]);text=text[:-len(prior["main"])]+fake+source+main
text=text.replace("FnOnce(&mut (),&mut Effect)","FnOnce(&mut Self,&mut Effect)").replace("f(&mut (),&mut e)","f(self,&mut e)")
if not __import__("os").environ.get("REFERENCE_HARNESS_EXTRACT_ONLY"):
    with tempfile.TemporaryDirectory(prefix="cell-revision-",dir=ticket/"🗑️generated") as d:
     d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(text);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=20)
    print("actual pinned staged-cell revision matched independent XML framing under one-unit grants")
