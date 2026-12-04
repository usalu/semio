"""🧪 Exercise actual sparse replacement publication against independent XML."""
from pathlib import Path
import tempfile
import subprocess
from xml.dom import minidom

ticket = Path(__file__).parent
fixture = ticket / "audit-xlsx-paid-replacement-revision.py"
text = fixture.read_text().split("checks = r")[0]
sample = {"__file__": str(fixture), "__name__": "projection_fixture"}
exec(compile(text, str(fixture), "exec"), sample)
prior = sample["prior"]
support = sample["support"]
support = support.replace("extern crate self as semio_framework_value;", """
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_inferences;
extern crate self as semio_s_artifact_stdio_xml;
pub struct XlsxCellAddress { part_path:String, node_path:Vec<usize> }
struct StoreCellSource(Position);
#[derive(Clone,Copy)] struct Position { path:[usize;3] }
impl StoreCellSource { fn position_for(&self,address:retained_clone::RetainedCloneRef<'_,XlsxCellAddress>)->Option<Position>{(address.id==3).then_some(self.0)} }
#[derive(Clone,Copy,Debug)] enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
""".replace("#[derive(Clone,Copy,Debug)] enum RetainedCloneStep","#[derive(Clone,Copy)] enum RetainedCloneStep"))
support = support.replace("pub mod vocabulary { pub mod revision {", """
pub mod inferences { pub mod cell_address { pub use crate::XlsxCellAddress; } }
pub mod snapshot { pub use crate::XmlNode; }
pub mod diff { pub use crate::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta, XmlNodeDiff, XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff}; }
pub mod vocabulary { pub mod revision {
""")
support += "pub use standards::v_ecma_376::subsets::base::schema;"
a = "pub fn get(self)->&'a T{self.value}"
b = r"""
pub fn project<U>(self,_:usize,f:impl for<'b> FnOnce(&'b T)->&'b U)->RetainedCloneRef<'a,U>{RetainedCloneRef{value:f(self.value),id:self.id}}
pub fn try_project<U,E>(self,_:usize,f:impl for<'b> FnOnce(&'b T)->Result<&'b U,E>)->Result<RetainedCloneRef<'a,U>,E>{Ok(RetainedCloneRef{value:f(self.value)?,id:self.id})}
pub fn projection_demand<U>()->RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<RetainedCloneRef<'static,U>>(), depth:1 } }
pub fn projection_work_demand(access:u64)->Result<u64,ValueError>{Ok(access+1)}
pub fn project_paid<U>(
    self, _:usize, access:u64, max:u64, grant:RetirementDemand,
    choose:impl FnOnce(&'a T)->RetainedWorkOutcome<&'a U>,
)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,U>,RetainedCloneProgress)>> {
    let demand=RetirementDemand { copy_bytes: std::mem::size_of::<(&U,u64)>(), depth:1 };
    if max<access+1 || grant.copy_bytes<demand.copy_bytes { return RetainedWorkOutcome{result:Ok(None),work:0}; }
    RetainedWorkOutcome { result:choose(self.value).result.map(|value|Some((RetainedCloneRef{value,id:self.id},RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes}))),work:u128::from(access+1) }
}
"""
# The synthetic reference quote does not need a 'static generic parameter.
b = b.replace("size_of::<RetainedCloneRef<'static,U>>()","size_of::<(&U,u64)>()")
support = support.replace(a, a+b)
support += r'''
pub enum XmlNodeDiff { Element(XmlElementDiff), Replace{node:Option<XmlNode>} }
pub struct XmlElementDiff{ name:Option<String>,attributes:Option<()>,children:Option<XmlChildrenDiff> }
#[derive(Default)] pub struct XmlChildrenDiff{ removed:Vec<usize>,added:Vec<()>,modified:Vec<XmlChildModified> }
pub struct XmlChildModified{ index:usize,diff:XmlNodeDiff }
#[derive(Default)] pub struct XmlDiff{ root:Option<XmlNodeDiff>,prolog:Option<()>,epilog:Option<()>,doctype:Option<()>,declaration:Option<()> }
pub struct XlsxXmlPartDiff{ content_type:Option<String>, document:Option<XmlDiff> }
pub struct XlsxXmlPartModification{ id:String,patch:XlsxXmlPartDiff }
#[derive(Default)] pub struct XlsxXmlPartsDelta{ modified:Vec<XlsxXmlPartModification>,removed:Vec<()>,inserted:Vec<()>,moved:Vec<()> }
pub struct XlsxDiff{ opc:Option<()>,xml_parts:Option<XlsxXmlPartsDelta> }
'''
checks = r'''
use projection::ReplacementDiffBinding as Binding;
use framing::{ReplacementDiffParts, frame_replacement_paid, replacement_frame_demand};
use retained_clone::{OriginalSourceTurnIdentity as Turn,RetainedCloneRef as Ref};
fn wrap(node:XmlNode, path:[usize;3], part:&str)->XlsxDiff {
    let root=path.iter().rev().fold(XmlNodeDiff::Replace{node:Some(node)},|diff,&index|
        XmlNodeDiff::Element(XmlElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{removed:vec![],added:vec![],modified:vec![XmlChildModified{index,diff}]})}));
    let patch=XlsxXmlPartDiff{content_type:None,document:Some(XmlDiff{root:Some(root),..Default::default()})};
    XlsxDiff{opc:None,xml_parts:Some(XlsxXmlPartsDelta{modified:vec![XlsxXmlPartModification{id:part.into(),patch}],removed:vec![],inserted:vec![],moved:vec![]})}
}
fn effect(work: &mut u128,granted: RetirementDemand,remaining:u64)->RetainedAllocationEffect<'_> {
    RetainedAllocationEffect{granted,remaining,work,source:Some(Turn(5))}
}
fn check(node:XmlNode, foreign:XmlNode) {
    let path=[1,0,2];
    let position=StoreCellSource(Position{path});
    let part="xl/表-東京.xlsx";
    let address=XlsxCellAddress{part_path:part.into(),node_path:path.to_vec()};
    let target=Ref{value:&address,id:3};
    let wrong=Ref{value:&address,id:33};
    let mut before=None;
    let mut staged=ReplacementDiffParts {part_path:Some(part.into()),node:Some(node.clone()),cell:Vec::with_capacity(1),row:Vec::with_capacity(1),sheet_data:Vec::with_capacity(1),parts:Vec::with_capacity(1)};
    let allocations=(staged.cell.as_ptr(),staged.row.as_ptr(),staged.sheet_data.as_ptr(),staged.parts.as_ptr());
    let mut construction=0;
    let grant=replacement_frame_demand();
    assert!(matches!(frame_replacement_paid(&position,target,&mut staged,&mut before,&mut effect(&mut construction,grant,11)).unwrap(),RetainedCloneStep::Progress(_)));
    assert!(frame_replacement_paid(&position,wrong,&mut staged,&mut before,&mut effect(&mut construction,grant,12)).is_err());
    assert!(staged.node.is_some() && before.is_none());
    assert!(matches!(frame_replacement_paid(&position,target,&mut staged,&mut before,&mut effect(&mut construction,grant,12)).unwrap(),RetainedCloneStep::Complete(_)));
    let published=before.as_ref().unwrap().xml_parts.as_ref().unwrap();
    assert_eq!(published.modified.as_ptr(),allocations.3);
    let mut subtree=published.modified[0].patch.document.as_ref().unwrap().root.as_ref().unwrap();
    for allocation in [allocations.2,allocations.1,allocations.0] {
        let XmlNodeDiff::Element(element)=subtree else { unreachable!() };
        let modified=&element.children.as_ref().unwrap().modified;
        assert_eq!(modified.as_ptr(),allocation);
        subtree=&modified[0].diff;
    }
    assert!(staged.node.is_none() && staged.part_path.is_none());
    let mut owner=None;
    let mut used=0;
    let birth=Binding::binding_demand();
    let check=Binding::path_demand();
    let projection=Binding::projection_demand();
    let work=Binding::projection_work().unwrap();
    let wrong_shape=Some(wrap(node.clone(),[1,0,1],part));
    assert!(Binding::receive(&position,target,&wrong_shape,&mut owner,&mut effect(&mut used,birth,12)).is_err());
    let wrong_doc=Some(wrap(node.clone(),path,"xl/表-京東.xlsx"));
    Binding::receive(&position,target,&wrong_doc,&mut owner,&mut effect(&mut used,birth,12)).unwrap();
    assert!(owner.as_mut().unwrap().advance_path(target,&wrong_doc,99,&mut effect(&mut used,check,99)).is_err());
    Binding::retire(&mut owner,&mut effect(&mut used,birth,1)).unwrap();
    for cut in 0..=part.len(){
        Binding::receive(&position,target,&before,&mut owner,&mut effect(&mut used,birth,12)).unwrap();
        let pointer=owner.as_mut().unwrap();
        assert!(!pointer.matches_publication(&before));
        assert!(pointer.advance_path(wrong,&before,2,&mut effect(&mut used,check,2)).is_err());
        for i in 0..cut {
            let step=pointer.advance_path(target,&before,2,&mut effect(&mut used,check,2)).unwrap();
            assert_eq!(matches!(step,RetainedCloneStep::Complete(_)),i+1==part.len());
        }
        if cut==part.len() {
            assert!(pointer.matches_publication(&before));
            let outward=before.take().unwrap();
            assert!(!pointer.matches_publication(&before));
            let other=wrap(foreign.clone(),path,part);
            assert!(pointer.project(target,Ref{value:&other,id:8},&mut effect(&mut used,projection,work)).result.is_err());
            let admitted=Ref{value:&outward,id:2};
            assert!(pointer.project(target,admitted,&mut effect(&mut used,projection,work-1)).result.unwrap().is_none());
            let (authored,_)=pointer.project(target,admitted,&mut effect(&mut used,projection,work)).result.unwrap().unwrap();
            assert_eq!(authored.get(),&node);
            let reborrowed=pointer.reborrow(target,admitted).unwrap();assert!(std::ptr::eq(reborrowed.get(),authored.get()));
            assert!(pointer.reborrow(target,Ref{value:&other,id:8}).is_err());assert!(pointer.reborrow(wrong,admitted).is_err());
            before=Some(outward);
        }
        Binding::retire(&mut owner,&mut effect(&mut used,birth,1)).unwrap();
        assert!(owner.is_none());
    }
}
'''
adapter = sample["adapter"].with_name("replacement-projection.rs")
framer = adapter.with_name("replacement-frame.rs")
node = minidom.parseString('<c r="C1"><is><r><t>東京</t></r></is></c>').documentElement
foreign = minidom.parseString('<c r="C1"><v>99</v></c>').documentElement
encode = sample["encode"]
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    # The canonical XML stub already implements XML structural equality.
    main.write_text(prior["support"] + prior["revision"] + sample["address"] + prior["includes"] + "use removal::*; use insertion::*;\n" + support +
                    f'#[path="{adapter.resolve()}"] mod projection;\n#[path="{framer.resolve()}"] mod framing;\n' + checks + f"fn main(){{check({encode(node)},{encode(foreign)});}}")
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print("Actual replacement publication reissues the exact authored node and rejects the same-path foreign diff")
