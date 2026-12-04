"""🧪 Exercise actual paid root selection against shaped Store effects and independent XML fixtures."""
from pathlib import Path
import tempfile, subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-selection.py"
setup=fixture.read_text().split("\nencode = sample",1)[0]
scope={"__file__":str(fixture),"__name__":"root_selection_fixture"}
exec(compile(setup,str(fixture),"exec"),scope)
sample=scope["sample"]
support=scope["support"].replace("use issuing::SetCellReplacementSources;","pub use issuing::SetCellReplacementSources;")
support = support.replace("pub use crate::{RetainedClone,start_retained_close};", "pub use crate::{RetainedClone,RetainedCloneClose,start_retained_close};")
support += "\nextern crate self as semio_s_artifact_stdio_xlsx_base_retained_inverse;\npub use issuing::{SetCellReplacementSource,project_set_cell_replacement_sources,set_cell_replacement_source_quote};\npub use selection::{StoreReplacementSelection,ReplacementSelectionStep as SelectionStep};\n"
glue=scope["glue"].split("fn selection_case(",1)[0]
glue=glue.replace("use selection::{StoreReplacementSelection as Selection,ReplacementSelectionStep,ReplacementSelectionSources};","pub use selection::{ReplacementSelectionStep,ReplacementSelectionSources};\nuse selection::StoreReplacementSelection as Selection;")
source=sample["edition"].parent/"🧳️retained-store/selection.rs"
mounts=scope["mounts"]+f'\n#[path="{source.resolve()}"] mod root_selection;'
encode=sample["encode"]
root=scope["minidom"].parseString('<worksheet xmlns="%s"><sheetData><row><c r="B1"><v>7</v></c></row></sheetData></worksheet>'%sample["namespace"]).documentElement
import sys
sys.path.insert(0,str(ticket/"🗑️generated/openpyxl"))
from openpyxl.utils.cell import coordinate_from_string
assert coordinate_from_string("B1") == ("B",1)
assert coordinate_from_string("C1") != coordinate_from_string("B1")
node=scope["minidom"].parseString('<c xmlns="%s" r="B1"><v>9</v></c>'%sample["namespace"]).documentElement
wrong=scope["minidom"].parseString('<c xmlns="%s" r="C1"><v>9</v></c>'%sample["namespace"]).documentElement
law=r"""
fn main(){
 for (authored,reject) in [(false,false),(true,false),(true,true)] {
  let mut saw_ready=false;let mut saw_refused=false;
  for cut in (0..15).chain(std::iter::once(400)) {
   let worksheet=XlsxSnapshot{root: ROOT};
   let mutation=AuthoredDraft{address:XlsxCellAddress{part_path:"xl/sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()},value:XlsxCellValue::Number(9.0),node:if authored {Some(if reject {WRONG} else {NODE})} else {None}};
   let draft=Ref{value:&mutation,id:3};let snapshot=Ref{value:&worksheet,id:2};
   let mut used=0;let mut actual=None;let mut slot=None;
   let (q,w)=root_selection::RootSelection::receive_quote::<AuthoredDraft>().unwrap();
   assert!(root_selection::RootSelection::receive(draft,snapshot,&mut slot,&mut issued(&mut used,&mut actual,q,w-1)).result.unwrap().is_none());
   root_selection::RootSelection::receive(draft,snapshot,&mut slot,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
   let owner=slot.as_mut().unwrap();
   for _ in 0..cut {
    let (q,w)=owner.advance_quote::<AuthoredDraft>(128).unwrap();
    let wrong=Ref{value:&mutation,id:33};
    let mut foreign_effect=issued(&mut used,&mut actual,q,w);foreign_effect.source=Some(Turn(8));
    assert!(owner.advance(draft,snapshot,128,&mut foreign_effect).result.is_err());
    assert!(owner.advance(wrong,snapshot,128,&mut issued(&mut used,&mut actual,q,w)).result.is_err());
    if w>0 {assert!(owner.advance(draft,snapshot,128,&mut issued(&mut used,&mut actual,q,w-1)).result.unwrap().is_none());}
    let mut next_dispatch=issued(&mut used,&mut actual,q,w);next_dispatch.source=Some(Turn(107));
    match owner.advance(draft,snapshot,128,&mut next_dispatch).result.unwrap().unwrap() {
      root_selection::RootSelectionStep::Ready(_)=>{
        assert!(owner.selected().is_some());let (q,w)=owner.sources_quote::<AuthoredDraft>().unwrap();
        assert!(owner.sources(draft,snapshot,&mut issued(&mut used,&mut actual,q,w-1)).result.unwrap().is_none());
        let wrong=Ref{value:&mutation,id:99};assert!(owner.sources(wrong,snapshot,&mut issued(&mut used,&mut actual,q,w)).result.is_err());
        let (source,_)=owner.sources(draft,snapshot,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
        assert_eq!(matches!(source,ReplacementSelectionSources::Authored(_)),authored);
        saw_ready=true;break;}
      root_selection::RootSelectionStep::Refused(_,_)=>{assert!(owner.selected().is_none());saw_refused=true;break;}
      _=>{}
    }
   }
   for _ in 0..20 {if owner.terminal_is_empty(){break;} let (q,w)=owner.close_quote().unwrap();owner.close(&mut issued(&mut used,&mut actual,q,w)).unwrap();}
   assert!(owner.terminal_is_empty());
   let q=root_selection::RootSelection::custody_demand();
   root_selection::RootSelection::retire(&mut slot,&mut issued(&mut used,&mut actual,q,1)).unwrap();
   assert!(slot.is_none());
  }
  assert_eq!(saw_ready,!reject);assert_eq!(saw_refused,reject);
 }
}
""".replace("ROOT",encode(root)).replace("NODE",encode(node)).replace("WRONG",encode(wrong))
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["checks"]+glue+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual root selection: paid admission, foreign source denial and cancellation passed for both source modes")
