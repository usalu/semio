"""🧪 Exercise authored equality scope with exact pending projection recovery."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-draft-drive.py"
scope={"__file__":str(fixture),"__name__":"equality_drive_fixture"}
exec(compile(fixture.read_text().split("\nlaw=r",1)[0],str(fixture),"exec"),scope)
support=scope["support"]+"""
pub use replay::quote_replacement_equality_from_roots;
impl StoreReplacementEquality{
 fn advance_into<'r>(&mut self,_:Ref<'_,XmlNode>,_:Ref<'_,XmlNode>,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  if !recover {assert!(effect.performed(1)?);Ok(None)}else{Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 }
}
"""
root=scope["scope"]["scope"]["sample"]["edition"].parent/"🧳️retained-store/equality-drive.rs"
mounts=scope["mounts"]+f'\n#[path="{root.resolve()}"] mod equality_driver;'
law=r"""
fn main(){
 let snapshot_value=XlsxSnapshot{root: ROOT};
 let mutation=AuthoredDraft{address:XlsxCellAddress{part_path:"xl/sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()},value:XlsxCellValue::Number(9.0),node:Some(NODE)};
 let snapshot=Ref{value:&snapshot_value,id:2};let source=Ref{value:&mutation,id:3};let mut used=0;let mut actual=None;let mut root=None;
 let(q,w)=RootSelection::receive_quote::<AuthoredDraft>().unwrap();
 RootSelection::receive(source,snapshot,&mut root,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
 let selected=root.as_mut().unwrap();
 for _ in 0..400{
  if selected.selected().is_some(){break}
  let(q,w)=selected.advance_quote::<AuthoredDraft>(128).unwrap();
  if let root_selection::RootSelectionStep::Refused(_,why)=selected.advance(source,snapshot,128,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap(){panic!("{}",why)}
 }
 assert!(selected.selected().is_some());
 let mut owner=StoreReplacementEquality;let mut drive=equality_driver::ReplacementEqualityDrive::default();
 let(q,w)=drive.quote(selected,snapshot,source,&owner,4096,4096).unwrap();
 RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(71));
 assert!(drive.advance_into(selected,snapshot,source,&mut owner,4096,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).unwrap().is_none());
 assert!(drive.pending());let before=used;
 RECOVER.with(|v|v.set(true));ACTION.with(|v|v.set(72));
 assert!(drive.advance_into(selected,snapshot,source,&mut owner,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).is_err());
 ACTION.with(|v|v.set(71));let result=drive.advance_into(selected,snapshot,source,&mut owner,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).unwrap();
 assert!(result.is_some()&&!drive.pending());assert_eq!(used,before);
 for _ in 0..20 {if selected.terminal_is_empty(){break}let(d,w)=selected.close_quote().unwrap();selected.close(&mut issued(&mut used,&mut actual,d,w)).unwrap();}
 assert!(selected.terminal_is_empty());let q=RootSelection::custody_demand();RootSelection::retire(&mut root,&mut issued(&mut used,&mut actual,q,1)).unwrap();
}
""".replace("ROOT",scope["scope"]["scope"]["encode"](scope["scope"]["scope"]["root"])).replace("NODE",scope["scope"]["node"])
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["checks"]+scope["glue"]+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual authored equality scope: exact pending action and zero-Work recovery passed")
