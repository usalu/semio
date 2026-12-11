from pathlib import Path
import subprocess, tempfile

root = Path.cwd()
base = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any"
leaf = (base / "🧬️schema/🧬️mutations/🏛️change-footing-interface/🦀️.rs").read_text()
methods = leaf[leaf.index("    fn diff(&self, base:"):leaf.rfind("\n}")]
macro = root / "✏️s/🔌️plugins/📕️norm/⚖️compliance/🩹️row-patch/🦀️.rs"
source = r'''#![allow(dead_code,unused_variables)]
#[path = "MACRO"] mod real_patch;
#[derive(Clone,Debug,Default,PartialEq)] struct Footing { id:String, base_interface_friction_deg:Option<f64>, base_interface_reference:Option<String> }
#[derive(Clone,Debug,Default,PartialEq)] struct En1997Snapshot { footings:Vec<Footing> }
#[derive(Clone,Debug,Default,PartialEq)] struct En1997FootingsPatch { base_interface_friction_deg:Option<f64>, clear_base_interface_friction_deg:Option<bool>, base_interface_reference:Option<String>, clear_base_interface_reference:Option<bool> }
impl En1997FootingsPatch {
 fn apply(&self,row:&mut Footing) { nested_patch!(@commit self row capability clearable base_interface_friction_deg = (clear_base_interface_friction_deg)); nested_patch!(@commit self row capability clearable base_interface_reference = (clear_base_interface_reference)); }
 fn absorb(&mut self,later:Self) { nested_patch!(@absorb self later clearable base_interface_friction_deg = (clear_base_interface_friction_deg)); nested_patch!(@absorb self later clearable base_interface_reference = (clear_base_interface_reference)); }
 fn inverse(&self,row:&Footing)->Self { Self { base_interface_friction_deg:nested_patch!(@inverse self row clearable base_interface_friction_deg = (clear_base_interface_friction_deg)), clear_base_interface_friction_deg:nested_patch!(@inverse self row clear clear_base_interface_friction_deg = (base_interface_friction_deg)), base_interface_reference:nested_patch!(@inverse self row clearable base_interface_reference = (clear_base_interface_reference)), clear_base_interface_reference:nested_patch!(@inverse self row clear clear_base_interface_reference = (base_interface_reference)) } }
}
#[derive(Clone,Debug,Default,PartialEq)] struct En1997FootingsRows { id:String, patch:En1997FootingsPatch }
impl En1997FootingsRows { fn modification(id:&str,patch:En1997FootingsPatch)->Self { Self{id:id.into(),patch} } }
#[derive(Clone,Debug,Default,PartialEq)] struct En1997Diff { footings:Option<En1997FootingsRows> }
mod protocol {
 #[derive(Debug)] pub struct MutationOutcome<T> { pub diff:Option<T>,pub error:bool,pub no_op:bool }
 impl<T> MutationOutcome<T> { pub fn new(v:T)->Self{Self{diff:Some(v),error:false,no_op:false}} pub fn empty()->Self{Self{diff:None,error:false,no_op:false}} pub fn error(_:&str,_:&str,_:Vec<String>)->Self{Self{diff:None,error:true,no_op:false}} pub fn warning(mut self,_:&str,_:&str)->Self{self.no_op=true;self} }
}
mod semio_framework_value { #[derive(Debug)] pub struct ValueError; }
#[derive(Clone,Debug,PartialEq)] struct ChangeFootingInterface { id:String,friction_deg:Option<f64>,reference:Option<String> }
type Op=ChangeFootingInterface;
impl ChangeFootingInterface {
METHODS
}
fn apply(doc:&mut En1997Snapshot,diff:&En1997Diff){let rows=diff.footings.as_ref().unwrap();rows.patch.apply(doc.footings.iter_mut().find(|f|f.id==rows.id).unwrap());}
fn event(deg:Option<f64>,reference:Option<&str>)->ChangeFootingInterface {ChangeFootingInterface{id:"F".into(),friction_deg:deg,reference:reference.map(str::to_owned)}}
fn main(){
 let mut doc=En1997Snapshot{footings:vec![Footing{id:"F".into(),..Default::default()},Footing{id:"G".into(),..Default::default()}]};let initial=doc.clone();
 let e1=event(Some(20.0),None);let d1=e1.diff(&doc).diff.unwrap();apply(&mut doc,&d1);
 let e2=event(Some(20.0),Some("report"));let d2=e2.diff(&doc).diff.unwrap();let mid=doc.clone();apply(&mut doc,&d2);
 assert_eq!(doc.footings[0].base_interface_reference.as_deref(),Some("report"));assert_eq!(doc.footings[1],initial.footings[1]);
 let inverse=e2.inverse(&mid).unwrap().remove(0);let undo=inverse.diff(&doc).diff.unwrap();apply(&mut doc,&undo);assert_eq!(doc,mid);
 let mut combined=d1.footings.as_ref().unwrap().patch.clone();combined.absorb(d2.footings.as_ref().unwrap().patch.clone());let mut row=initial.footings[0].clone();combined.apply(&mut row);assert_eq!(row.base_interface_reference.as_deref(),Some("report"));let back=combined.inverse(&initial.footings[0]);back.apply(&mut row);assert_eq!(row,initial.footings[0]);
 let clear=event(None,None);let d3=clear.diff(&doc).diff.unwrap();apply(&mut doc,&d3);assert_eq!(doc,initial);assert!(clear.diff(&doc).no_op);let mut missing=clear;missing.id="missing".into();assert!(missing.diff(&doc).error);
 println!("production interface mutation and clearable patch: set, clear, inverse, composition and isolation passed");
}
'''.replace("MACRO",str(macro)).replace("METHODS",methods)
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 file,exe=Path(d)/"interface_event.rs",Path(d)/"interface_event";file.write_text(source)
 subprocess.run(["rustc","--edition=2021","--crate-name","interface_event",str(file),"-o",str(exe)],check=True)
 subprocess.run([str(exe)],check=True)
if not any(generated.iterdir()): generated.rmdir()
