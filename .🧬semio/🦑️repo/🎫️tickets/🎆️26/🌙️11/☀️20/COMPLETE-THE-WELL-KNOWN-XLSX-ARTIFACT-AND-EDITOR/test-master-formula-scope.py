from pathlib import Path
import subprocess,hashlib
t=Path(__file__).parent.resolve()
b=t/"🗑️generated"
source=(b/"occupied-cell-text/alias-fixture.rs").read_text()
for name in ["select","paid","scoped"]:
 source=source.replace(f'#[path="{name}.rs"]',f'#[path="{b}/occupied-cell-text/{name}.rs"]')
source += r"""
mod shared_master_directory {
 #[derive(Clone,Copy)] pub struct Cell{pub path:[usize;3]}
 #[derive(Clone,Copy)] pub struct Master{pub cell:Cell,pub formula_child:usize}
}
impl<'a,T> retained_clone::RetainedCloneRef<'a,T>{
 pub fn projection_work_demand(w:u64)->Result<u64,ValueError>{Ok(w+5)}
 pub fn projection_demand<U>()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}
 pub fn project_paid<U,F>(self,_:usize,accessor:u64,maximum:u64,grant:RetainedCloneGrant,f:F)->RetainedWorkOutcome<Option<(retained_clone::RetainedCloneRef<'a,U>,RetainedCloneProgress)>> where F:FnOnce(&'a T)->RetainedWorkOutcome<&'a U>{
  if maximum<accessor+5||!retained_clone::retained_clone_grant_admits(grant,Self::projection_demand::<U>()){return RetainedWorkOutcome{result:Ok(None),work:0}}
  let turn=f(self.get());match turn.result {Ok(v)=>RetainedWorkOutcome{result:Ok(Some((retained_clone::RetainedCloneRef::new(v,self.source_identity()),RetainedCloneProgress::default()))),work:turn.work+5},Err(e)=>RetainedWorkOutcome{result:Err(e),work:turn.work}}
 }
 pub fn source_identity(&self)->u64{self.reference_identity().0}
}
#[path="__PROJ__"] mod master_formula_projection;
#[path="__SCOPE__"] mod master_formula_scope;
#[test] fn master_scope_selects_exact_path_and_retains_alias(){
 use shared_master_directory::{Cell,Master};
 use master_formula_scope::MasterFormulaScope;
 let snapshot=XlsxSnapshot{root:tree(node("c",&[],vec![node("f",&[],vec![txt("A1")]),node("f",&[],vec![txt("B2")])]))};
 let address=XlsxCellAddress{namespace_uri:"urn:x".into()};let sr=RetainedCloneRef::new(&snapshot,1);let ar=RetainedCloneRef::new(&address,2);
 let target=StoreCellSource{snap:sr.reference_identity(),addr:ar.reference_identity(),path:[0,0,0]};let root=target.reborrow_root(sr,ar).unwrap();
 let master=Master{cell:Cell{path:[0,0,0]},formula_child:1};
 let wrong_root_node=tree(node("c",&[],vec![node("f",&[],vec![])]));let wrong_root=RetainedCloneRef::new(&wrong_root_node,7);assert!(master_formula_projection::project_master_formula(&target,sr,ar,wrong_root,master,&mut effect(13,5)).result.is_err());
 let bad=Master{cell:Cell{path:[0,0,0]},formula_child:9};assert!(master_formula_projection::project_master_formula(&target,sr,ar,root,bad,&mut effect(13,5)).result.is_err());
 let mut scope=None;MasterFormulaScope::receive(&target,sr,ar,root,master,&mut scope,&mut effect(4,5)).unwrap();
 let owner=scope.as_mut().unwrap();let mut denied=effect(8,5);assert!(matches!(owner.admit(&target,sr,ar,root,&mut denied).result.unwrap(),RetainedCloneStep::Progress(_)));assert_eq!(denied.performed_work(),0);
 let mut projected_only=effect(13,5);assert!(matches!(owner.admit(&target,sr,ar,root,&mut projected_only).result.unwrap(),RetainedCloneStep::Progress(_)));assert_eq!(projected_only.performed_work(),13);
 let mut yes=effect(15,5);assert!(matches!(owner.admit(&target,sr,ar,root,&mut yes).result.unwrap(),RetainedCloneStep::Complete(_)));
 let formula=owner.borrow(&target,sr,ar,root,&effect(1,5)).unwrap();let XmlNode::Element{children,..}=formula.get()else{panic!()};let XmlNode::Text{text}= &children[0]else{panic!()};assert_eq!(text,"B2");
 let mut wrong=effect(16,5);wrong.dispatch=2;assert!(owner.borrow(&target,sr,ar,root,&wrong).is_err());
 owner.begin_close(&mut effect(1,5)).unwrap();assert!(matches!(owner.close(&target,sr,ar,root,&mut effect(1,5)).result.unwrap(),RetainedCloneStep::Progress(_)));assert!(matches!(owner.close(&target,sr,ar,root,&mut effect(1,5)).result.unwrap(),RetainedCloneStep::Complete(_)));assert!(matches!(MasterFormulaScope::retire(&mut scope,&mut effect(1,5)).unwrap(),RetainedCloneStep::Complete(_)));
}
"""
source=source.replace("__PROJ__",str(t/"master-formula-projection.rs")).replace("__SCOPE__",str(t/"master-formula-scope.rs"))
out=b/"master-formula-scope"
out.mkdir(parents=True,exist_ok=True)
(out/"fixture.rs").write_text(source)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021","--test",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture"),"master_scope_selects_exact_path_and_retains_alias"],check=True)
for f in ["master-formula-projection.rs","master-formula-scope.rs"]:print(f,hashlib.sha256((t/f).read_bytes()).hexdigest())
