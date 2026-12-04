"""🧪 Exercise paid coordination of authored coordinate, original numeric value, and array eligibility."""
from pathlib import Path
from xml.dom import minidom
import json
import tempfile
import subprocess

ticket = Path(__file__).parent
fixture = ticket / "audit-xlsx-replacement-draft.py"
setup = fixture.read_text().split("\nwith tempfile.TemporaryDirectory")[0]
sample = {"__file__": str(fixture), "__name__": "selection_fixture"}
exec(compile(setup, str(fixture), "exec"), sample)
includes = sample["includes"] + [("selection", sample["edition"] / "replacement-selection.rs")]
mounts = "\n".join(f'#[path="{path.resolve()}"] mod {module};' for module,path in includes)
support = sample["prior"]["support"] + sample["support"]
checks = sample["checks"]
glue = r'''
use selection::{StoreReplacementSelection as Selection,ReplacementSelectionStep,ReplacementSelectionSources};
pub enum StoreCellSourceStatus{ Progress, NeedWork(usize), Accepted, Stale, UnsupportedSharedString, UnsupportedDepth }
pub struct StoreCellSourceTurn{status:StoreCellSourceStatus,progress:RetainedCloneProgress}
fn fixed_mark(d:RetirementDemand)->RetainedCloneProgress { RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()} }
fn pay(e:&mut RetainedAllocationEffect<'_>,work:u64)->Result<(),ValueError>{if e.performed(work)? {Ok(())}else{Err(ValueError("work"))}}
struct ReplacementCellRevision;
struct ReplacementCellSources<'a,'b,'c>{worksheet:Ref<'a,XmlNode>,before:Ref<'b,XmlNode>,after:Ref<'c,XmlNode>,path:[usize;3]}
impl StoreCellSource {
    fn shared_revision_sources_quote()->Result<(RetirementDemand,u64),ValueError>{Ok((Self::receive_demand(),1))}
    fn project_shared_revision_sources<'a>(&self,_:Ref<'a,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(ReplacementCellSources<'a,'a,'a>,RetainedCloneProgress)>>{RetainedWorkOutcome{result:Err(ValueError("unexpected shared")),work:0}}
    fn shared_promotion_quote()->Result<(RetirementDemand,u64),ValueError>{Ok((Self::receive_demand(),1))}
    fn promote_shared(&mut self,_:Ref<'_,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,_:&ReplacementCellRevision,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let start=e.performed_work();let result=pay(e,1).map(|()|Some(fixed_mark(Self::receive_demand())));RetainedWorkOutcome{result,work:e.performed_work()-start}}
    fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}
    fn advance_demand(_:usize)->Result<RetirementDemand,ValueError>{Ok(Self::receive_demand())}
    fn receive(_:Ref<'_,XlsxSnapshot>,address:Ref<'_,XlsxCellAddress>,slot:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        pay(e,1)?; *slot=Some(Self(Position{path:address.get().node_path.as_slice().try_into().unwrap()}));
        Ok(RetainedCloneStep::Complete(fixed_mark(Self::receive_demand())))
    }
    fn advance(&mut self,_:Ref<'_,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,maximum:usize,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<StoreCellSourceTurn>{
        let start=e.performed_work();
        let result=pay(e,3).map(|()|StoreCellSourceTurn {status:if maximum==3 {StoreCellSourceStatus::NeedWork(4)} else {StoreCellSourceStatus::Accepted},progress:fixed_mark(Self::receive_demand())});
        RetainedWorkOutcome{result,work:e.performed_work()-start}
    }
    fn retire(slot:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        pay(e,1)?; *slot=None; Ok(RetainedCloneStep::Complete(fixed_mark(Self::receive_demand())))
    }
    fn node_demand()->RetirementDemand{Ref::<XlsxSnapshot>::projection_demand::<XmlNode>()}
    fn node_work()->Result<u64,ValueError>{Ref::<XlsxSnapshot>::projection_work_demand(4)}
    fn project_node<'a>(&self,snapshot:Ref<'a,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,grant:RetirementDemand,work:u64)->RetainedWorkOutcome<Option<(Ref<'a,XmlNode>,RetainedCloneProgress)>>{
        snapshot.project_paid(0,4,work,grant,|doc|{
            let mut node=&doc.root;
            for index in self.0.path {
                let XmlNode::Element{children,..}=node else { panic!() };
                node=&children[index];
            }
            RetainedWorkOutcome{result:Ok(node),work:4}
        })
    }
}
pub enum StoreCellArrayStep {Progress(RetainedCloneProgress),NeedWork(RetainedCloneProgress,usize),Member(RetainedCloneProgress,bool)}
impl StoreCellArrayMembership {
    fn custody_demand()->RetirementDemand{StoreCellSource::receive_demand()}
    fn receive(_: &StoreCellSource,s:Ref<'_,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,slot:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        pay(e,4)?;
        let XmlNode::Element{attrs,..}=&s.get().root else {panic!()};
        *slot=Some(Self(attrs.iter().any(|a|a.name=="array")));
        Ok(RetainedCloneStep::Complete(fixed_mark(Self::custody_demand())))
    }
    fn next_demand(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((Self::custody_demand(),2))}
    fn advance(&mut self,_:&StoreCellSource,_:Ref<'_,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,maximum:usize,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<StoreCellArrayStep>{
        let start=e.performed_work(); let result=pay(e,2).map(|()|{
            let mark=fixed_mark(Self::custody_demand());
            if maximum>4 { StoreCellArrayStep::Member(mark,self.0) } else {StoreCellArrayStep::NeedWork(mark,5)}
        }); RetainedWorkOutcome{result,work:e.performed_work()-start}
    }
    fn begin_close(&mut self,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{pay(e,1)?;Ok(RetainedCloneStep::Complete(fixed_mark(Self::custody_demand())))}
    fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(Self::custody_demand())}
    fn close(&mut self,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{pay(e,1)?;self.0=true;Ok(RetainedCloneStep::Complete(fixed_mark(Self::custody_demand())))}
    fn terminal_is_empty(&self)->bool{self.0}
    fn retire(slot:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{pay(e,1)?;*slot=None;Ok(RetainedCloneStep::Complete(fixed_mark(Self::custody_demand())))}
}
fn selection_case(root:XmlNode,node:XmlNode,expected:Option<f64>,reconstructed:bool,attrs:&[usize],prefix_bytes:usize){
    if reconstructed {
        if let Some(unchanged_number)=expected {
            selection_with_value(root.clone(),node.clone(),expected.map(XlsxCellValue::Number),reconstructed,attrs,prefix_bytes,unchanged_number);
        }
    }
    selection_with_value(root,node,expected.map(XlsxCellValue::Number),reconstructed,attrs,prefix_bytes,9.0);
}
fn selection_with_value(root:XmlNode,node:XmlNode,expected:Option<XlsxCellValue>,reconstructed:bool,attrs:&[usize],prefix_bytes:usize,requested:f64){
    let worksheet=XlsxSnapshot{root}; let snapshot=Ref{value:&worksheet,id:2};
    let address=XlsxCellAddress{part_path:"xl/sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()};
    let authored=ReplacementDraftSources{address:Ref{value:&address,id:3},part_path:Ref{value:&address.part_path,id:4},node:Ref{value:&node,id:5}};
    let mut wrong_authored=authored; wrong_authored.part_path.id=30;
    let mut used=0;let mut actual=None;let mut reached=false;
    let mutation=AuthoredDraft {
        address:XlsxCellAddress {part_path:address.part_path.clone(),node_path:address.node_path.clone(),namespace_uri:address.namespace_uri.clone()},
        value:XlsxCellValue::Number(requested),node:None,
    };
    let (original,foreign)=if reconstructed {
        let (quote,work)=issuing::set_cell_replacement_source_quote::<AuthoredDraft>().unwrap();
        let mut issue=|id|issuing::project_set_cell_replacement_sources(Ref{value:&mutation,id},&mut issued(&mut used,&mut actual,quote,work)).result.unwrap().unwrap().0;
        (ReplacementSelectionSources::Reconstructed(issue(3)),ReplacementSelectionSources::Reconstructed(issue(44)))
    }else{
        (authored.into(),wrong_authored.into())
    };
    for cut in 0..400 {
        let mut slot=None; let quote=Selection::custody_demand();
        Selection::receive(snapshot,original,&mut slot,&mut issued(&mut used,&mut actual,quote,0)).unwrap();
        assert!(slot.is_none());
        Selection::receive(snapshot,original,&mut slot,&mut issued(&mut used,&mut actual,quote,1)).unwrap();
        let owner=slot.as_mut().unwrap();
        let mut budget=0;
        for _ in 0..cut {
            let (quote,work)=owner.next_demand(budget).unwrap();
            assert!(owner.advance(snapshot,foreign,budget,&mut issued(&mut used,&mut actual,quote,work)).result.is_err());
            if work>0 {
                assert_eq!(owner.advance(snapshot,original,budget,&mut issued(&mut used,&mut actual,quote,work-1)).work,0);
                assert_eq!(owner.advance(snapshot,original,budget,&mut issued(&mut used,&mut actual,RetirementDemand{copy_bytes:quote.copy_bytes-1,..quote},work)).work,0);
            }
            let turn=owner.advance(snapshot,original,budget,&mut issued(&mut used,&mut actual,quote,work));
            assert!(turn.work<=u128::from(work));
            match turn.result.unwrap(){
                ReplacementSelectionStep::Progress(mark)=>assert!(mark.copied_bytes<=quote.copy_bytes),
                ReplacementSelectionStep::NeedWork(mark,needed)=>{assert!(mark.copied_bytes<=quote.copy_bytes&&needed>budget);budget=needed;}
                ReplacementSelectionStep::Ready(mark)=>{
                    assert!(mark.copied_bytes<=quote.copy_bytes);
                    let (old,_)=owner.original_value(snapshot,original,&mut issued(&mut used,&mut actual,OriginalDirectCellValue::value_demand(),4)).unwrap().unwrap();
                    assert_eq!(Some(old),expected);
                    let (quote,work)=Selection::original_node_quote().unwrap();
                    assert!(owner.original_node(snapshot,original,&mut issued(&mut used,&mut actual,quote,work-1)).result.unwrap().is_none());
                    let turn=owner.original_node(snapshot,foreign,&mut issued(&mut used,&mut actual,quote,work));
                    assert!(turn.result.is_err()&&turn.work==0);
                    let (picked,_)=owner.original_node(snapshot,original,&mut issued(&mut used,&mut actual,quote,work)).result.unwrap().unwrap();
                    let XmlNode::Element{children,..}=&worksheet.root else {panic!()};
                    let XmlNode::Element{children,..}=&children[0] else {panic!()};
                    let XmlNode::Element{children,..}=&children[0] else {panic!()};
                    assert!(std::ptr::eq(picked.get(),&children[0]));
                    let mut staged=None;
                    let birth=StoreReplacementDraft::receive_demand();
                    let work=StoreReplacementDraft::receive_work().unwrap();
                    assert!(owner.start_draft(snapshot,wrong_authored,&mut staged,&mut issued(&mut used,&mut actual,birth,work)).is_err());
                    let turn=owner.start_draft(snapshot,authored,&mut staged,&mut issued(&mut used,&mut actual,birth,work));
                    if let ReplacementSelectionSources::Reconstructed(typed)=original {
                        assert!(turn.is_err()&&staged.is_none());
                        let (quote,work)=Selection::numeric_layout_quote().unwrap();
                        let denied=owner.numeric_layout(snapshot,typed,&mut issued(&mut used,&mut actual,quote,work-1));
                        assert!(denied.result.unwrap().is_none()&&denied.work==0);
                        let ReplacementSelectionSources::Reconstructed(other)=foreign else {panic!()};
                        let rejected=owner.numeric_layout(snapshot,other,&mut issued(&mut used,&mut actual,quote,work));
                        assert!(rejected.result.is_err()&&rejected.work==0);
                        let layout=owner.numeric_layout(snapshot,typed,&mut issued(&mut used,&mut actual,quote,work));
                        assert_eq!(layout.work,u128::from(work));
                        let (layout,marks)=layout.result.unwrap().unwrap();
                        assert_eq!(marks.copied_bytes,quote.copy_bytes);
                        assert_eq!(layout.attribute_count(),attrs.len());
                        for (index,expected) in attrs.iter().enumerate(){assert_eq!(layout.original_attribute(index),Some(*expected));}
                        assert_eq!(layout.original_attribute(attrs.len()),None);
                        assert_eq!(layout.qualified_prefix_bytes(),prefix_bytes);
                        let mut wrong_value=typed.value();wrong_value.id+=1;
                        assert!(layout.matches(picked,typed.value())&&!layout.matches(picked,wrong_value));
                        let (quote,work)=Selection::numeric_draft_sources_quote().unwrap();
                        let result=owner.numeric_draft_sources(snapshot,typed,&mut issued(&mut used,&mut actual,quote,work));
                        assert_eq!(result.work,u128::from(work));
                        let (input,_)=result.result.unwrap().unwrap();
                        let mut layout=Some(layout);
                        let mut draft=None;
                        let (quote,work)=StoreReplacementDraft::receive_numeric_quote().unwrap();
                        StoreReplacementDraft::receive_numeric(input,&mut layout,&mut draft,&mut issued(&mut used,&mut actual,quote,work)).unwrap();
                        assert!(layout.is_none());
                        let location=owner.accepted(snapshot,original).unwrap();
                        let mut draft=draft.unwrap();
                        assert!(draft.demand(wrong_authored,4096,4096).is_err());
                        for _ in 0..800 {
                            if draft.published(){break;}
                            let (quote,work)=draft.demand(input,4096,4096).unwrap();
                            actual=None;
                            let turn=draft.advance_into(location,input,4096,4096,&mut issued(&mut used,&mut actual,quote,work),Reply::new(),false).unwrap();
                            if let Some(result)=turn { result.unwrap(); }
                            else { draft.advance_into(location,input,4096,4096,&mut issued(&mut used,&mut actual,quote,work),Reply::new(),true).unwrap().unwrap().unwrap(); }
                        }
                        let XmlNode::Element{attrs:original_attributes,..}=picked.get() else {panic!()};
                        let unchanged=Some(XlsxCellValue::Number(requested))==expected && !original_attributes.iter().any(|attr|attr.name=="t");
                        assert!(draft.published()&&draft.unchanged()==unchanged);
                        let diff=draft.take_diff().unwrap();
                        assert!(draft.take_diff().is_none()&&draft.demand(input,4096,4096).is_err());
                        if unchanged { assert!(draft.publication().is_none()&&diff.xml_parts.is_none()); }
                        else {
                            let binding=draft.publication().unwrap();
                            let number=binding.project(
                                typed.address(),Ref{value:&diff,id:6},
                                &mut issued(&mut used,&mut actual,ReplacementDiffBinding::projection_demand(),ReplacementDiffBinding::projection_work().unwrap()),
                            ).result.unwrap().unwrap().0;
                            let XmlNode::Element{children,..}=number.get() else { panic!() };
                            let [XmlNode::Element{children,..}]=children.as_slice() else { panic!() };
                            assert!(matches!(children.as_slice(),[XmlNode::Text{text}] if *text==requested.to_string()));
                        }
                        draft.begin_close_paid(&mut issued(&mut used,&mut actual,quote,1)).result.unwrap();
                        for _ in 0..64 {
                            if draft.terminal_is_empty(){break;}
                            let (quote,work)=draft.close_quote(4096).unwrap();
                            actual=None;
                            draft.close_into(None,4096,&mut issued(&mut used,&mut actual,quote,work),Reply::new(),false).unwrap().unwrap().unwrap();
                        }
                        assert!(draft.terminal_is_empty());
                        reached=true;break;
                    }
                    turn.unwrap();
                    let mut stage=staged.unwrap();
                    stage.begin_close_paid(&mut issued(&mut used,&mut actual,birth,1)).result.unwrap();
                    for _ in 0..24 {
                        if stage.terminal_is_empty(){break;}
                        let (quote,work)=stage.close_quote(4096).unwrap();
                        stage.close_into(None,4096,&mut issued(&mut used,&mut actual,quote,work),Reply::new(),false).unwrap().unwrap().unwrap();
                    }
                    assert!(stage.terminal_is_empty());
                    reached=true;break;
                }
                ReplacementSelectionStep::Shared(_)=>panic!("unexpected shared candidate"),
                ReplacementSelectionStep::Refused(mark,_)=>{assert!(mark.copied_bytes<=quote.copy_bytes&&expected.is_none()); reached=true;break;}
            }
        }
        for _ in 0..12 {
            if owner.terminal_is_empty(){break;}
            let (quote,work)=owner.close_quote().unwrap();
            assert!(matches!(owner.close(&mut issued(&mut used,&mut actual,quote,work-1)).unwrap(),RetainedCloneStep::Progress(_)));
            owner.close(&mut issued(&mut used,&mut actual,quote,work)).unwrap();
        }
        assert!(owner.terminal_is_empty());
        Selection::retire(&mut slot,&mut issued(&mut used,&mut actual,quote,1)).unwrap();
        assert!(slot.is_none());
        if reached { break; }
    }
    assert!(reached);
}
'''
encode = sample["encode"]
namespace = sample["namespace"]
cases = json.loads((sample["edition"] / "🧪️tests/🧫️fixtures/layout.json").read_text())
rust_cases = []
for case in cases:
    old, authored, array_member = case["original"], case["authored"], case["array"]
    extra = ' array="1"' if array_member else ""
    root = minidom.parseString(f'<worksheet xmlns="{namespace}" xmlns:值="{namespace}"{extra}><sheetData><row>{old}</row></sheetData></worksheet>').documentElement
    prior = root.getElementsByTagNameNS(namespace, "c")[0]
    node = minidom.parseString(f'<row xmlns="{namespace}">{authored}</row>').documentElement.firstChild
    computed = not array_member and (not prior.childNodes or
        len(prior.childNodes) == 1 and prior.firstChild.localName == "v")
    ready = prior.getAttribute("r") == node.getAttribute("r") and computed
    attrs = [i for i in range(prior.attributes.length) if prior.attributes.item(i).name != "t"]
    prefix = len((prior.prefix + ":").encode()) if prior.prefix else 0
    assert (ready, computed, attrs, prefix) == (case["authoredAccepts"],case["computedAccepts"],case["attributes"],case["prefixBytes"])
    prior_value = case["priorValue"]
    if isinstance(prior_value, bool):
        assert prior.getAttribute("t") == "b" and prior.firstChild.firstChild.data == ("1" if prior_value else "0")
        value = f'Some(XlsxCellValue::Boolean({str(prior_value).lower()}))'
    elif prior_value is None:
        if computed:
            assert not prior.childNodes
        value = "Some(XlsxCellValue::Empty)"
    else:
        assert float(prior.firstChild.firstChild.data) == prior_value
        value = f'Some(XlsxCellValue::Number({float(prior_value)}))'
    expected = value if ready else "None"
    prospective = value if computed else "None"
    rust_cases.append(f"selection_with_value({encode(root)},{encode(node)},{expected},false,&{attrs},{prefix},9.0);")
    rust_cases.append(f"selection_with_value({encode(root)},{encode(node)},{prospective},true,&{attrs},{prefix},9.0);")
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    main.write_text(support + "\n" + mounts + "\n" + checks + glue + "fn main(){" + "".join(rust_cases) + "}")
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print("Actual replacement selection, coordinate, numeric and draft admission law passed with shaped Store location and array turns")
