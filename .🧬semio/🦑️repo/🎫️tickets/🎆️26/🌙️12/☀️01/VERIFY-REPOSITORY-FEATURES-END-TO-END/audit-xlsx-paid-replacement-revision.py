"""🧪 Compare the paid replacement revision with an independent XML reader."""
from pathlib import Path
import tempfile
import subprocess
from xml.dom import minidom

ticket = Path(__file__).parent
fixture = ticket / "audit-xlsx-numeric-inverse-revision.py"
fixture_text = fixture.read_text().split("ticket=Path(__file__).parent")[0]
sample = {"__file__": str(fixture), "__name__": "replacement_fixture"}
exec(compile(fixture_text, str(fixture), "exec"), sample)
prior = sample["prior"]
encode = sample["rust"]
revision = sample["revision"]
revision_source = prior["module"].read_text()
address = revision_source[revision_source.index("#[derive(Clone, Copy, Debug)]\npub struct RevisionAddressCursor"):]
adapter = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "🧬️schema/🧬️mutations/↩️retained-inverse/replacement-revision.rs"
support = r'''
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod vocabulary { pub mod revision {
    pub use crate::{MaterializedRevisionView,RevisionAddressCursor,RevisionHashStream,RevisionTreeFrame,RevisionTreeStatus,XmlNode};
    pub use crate::replacement::WorksheetCellReplacementView;
} } } } } } }
#[derive(Clone,Copy,Debug)] struct ValueError(&'static str);
impl ValueError {
    fn invariant(s: &'static str)->Self{Self(s)}
    fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}
}
#[derive(Clone,Copy,Default)] struct RetainedCloneProgress { copied_items:usize, copied_bytes:usize }
#[derive(Clone,Copy,Default)] struct RetirementDemand { copy_bytes:usize, depth:usize }
struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}
struct RetainedAllocationEffect<'a>{granted:RetirementDemand,remaining:u64,work:&'a mut u128,source:Option<retained_clone::OriginalSourceTurnIdentity>}
impl RetainedAllocationEffect<'_>{
    fn grant(&self)->RetirementDemand{self.granted}
    fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}
    fn performed_work(&self)->u128{*self.work}
    fn work_source_turn(&self)->Option<retained_clone::OriginalSourceTurnIdentity>{self.source}
    fn performed(&mut self,units:u64)->Result<bool,ValueError>{if units>self.remaining{return Ok(false)}self.remaining-=units;*self.work+=u128::from(units);Ok(true)}
}
mod retained_clone {
    use super::*;
    #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIdentity(pub u64);
    #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIssuerIdentity(pub u64);
    impl OriginalSourceTurnIdentity { pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0 % 10)} }
    pub struct RetainedCloneRef<'a,T>{ pub value:&'a T, pub id:u64 }
    impl<T> Copy for RetainedCloneRef<'_,T>{}
    impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
    impl<'a,T> RetainedCloneRef<'a,T>{
        pub fn get(self)->&'a T{self.value}
        pub fn reference_identity(self)->(u64,usize,usize,usize){(self.id,self.value as *const _ as usize,0,0)}
    }
    pub fn retained_clone_grant_admits(grant:RetirementDemand,demand:RetirementDemand)->bool{grant.copy_bytes>=demand.copy_bytes&&grant.depth>=demand.depth}
}
'''
if __name__ == "__main__":
    import runpy
    runpy.run_path(str(ticket / "audit-xlsx-replacement-shared-revision.py"), run_name="__main__")
    raise SystemExit(0)

checks = r'''
use probe::{ReplacementCellRevision,ReplacementCellSources,ReplacementRevisionStep};
use retained_clone::{OriginalSourceTurnIdentity as Turn,RetainedCloneRef as Ref};
fn issued(work: &mut u128, granted: RetirementDemand, remaining:u64, source:u64)->RetainedAllocationEffect<'_> {
    RetainedAllocationEffect{granted,remaining,work,source:Some(Turn(source))}
}
fn at<'a>(node:&'a XmlNode, indices:&[usize])->&'a XmlNode {
    indices.iter().fold(node,|root,i|match root{XmlNode::Element{children,..}=>&children[*i],_=>unreachable!()})
}
fn check(before:XmlNode,after:XmlNode,path:[usize;3],digest:u64) {
    let source=ReplacementCellSources{worksheet:Ref{value:&before,id:1},before:Ref{value:at(&before,&path),id:2},after:Ref{value:at(&after,&path),id:3},path};
    let mut wrong=source; wrong.after.id=19;
    let mut wrong_path=source; wrong_path.path[2]+=1;
    let birth=ReplacementCellRevision::custody_quote();
    let mut output=None;
    let mut used=0;
    assert!(ReplacementCellRevision::receive(source,Default::default(),&mut output,&mut issued(&mut used,birth,7,5)).result.unwrap().is_none());
    assert_eq!(used,0);
    assert!(ReplacementCellRevision::receive(wrong_path,Default::default(),&mut output,&mut issued(&mut used,birth,8,5)).result.is_err());
    assert!(output.is_none());
    let tok=ReplacementCellRevision::token_quote();
    let mut completed=0;
    for cut in 0..=999 {
        let mut frames=Vec::new();
        ReplacementCellRevision::receive(source,Default::default(),&mut output,&mut issued(&mut used,birth,8,5)).result.unwrap().unwrap();
        let mut turn=0;
        let mut units=1;
        loop {
            let Some(owner)=output.as_mut() else { unreachable!() };
            let (grant,work)=ReplacementCellRevision::advance_quote(units).unwrap();
            let denied=owner.advance(source,&mut frames,units,&mut issued(&mut used,grant,work-1,5));
            assert_eq!(denied.work,0);
            let mismatch=owner.advance(wrong,&mut frames,units,&mut issued(&mut used,grant,work,5));
            assert!(mismatch.result.is_err());
            assert!(owner.advance(source,&mut frames,units,&mut issued(&mut used,grant,work,99)).result.is_err());
            if turn == cut { break; }
            let advanced=owner.advance(source,&mut frames,units,&mut issued(&mut used,grant,work,105));
            assert!(advanced.work<=u128::from(work));
            if let ReplacementRevisionStep::Ready(p)=advanced.result.as_ref().unwrap(){
                assert!(p.copied_bytes<=grant.copy_bytes);
                assert!(owner.token(wrong,&mut issued(&mut used,tok,4,5)).result.is_err());
                assert!(owner.token(source,&mut issued(&mut used,tok,3,5)).result.unwrap().is_none());
                let (hash,mark)=owner.token(source,&mut issued(&mut used,tok,4,205)).result.unwrap().unwrap();
                assert_eq!(hash,digest);
                assert_eq!(mark.copied_bytes,tok.copy_bytes);
                completed+=1;
                break;
            }
            match advanced.result.unwrap(){
                ReplacementRevisionStep::NeedFrames(p,n)=>{assert!(p.copied_bytes<=grant.copy_bytes);frames.resize(n,Default::default());},
                ReplacementRevisionStep::NeedBudget(p,n)=>{assert!(p.copied_bytes<=grant.copy_bytes);assert!(n>units);units=n;},
                ReplacementRevisionStep::Progress(p)=>assert!(p.copied_bytes<=grant.copy_bytes),
                ReplacementRevisionStep::Ready(_)=>unreachable!(),
            }
            turn+=1;
        }
        assert!(ReplacementCellRevision::retire(&mut output,&mut issued(&mut used,birth,1,77)).result.is_err());
        assert!(output.is_some());
        assert!(ReplacementCellRevision::retire(&mut output,&mut issued(&mut used,birth,1,305)).result.unwrap().is_some());
        if completed>0{assert!(turn>10);break;}
    }
    assert_eq!(completed,1);
}
'''
cases = [
    ('<worksheet><!--head--><sheetData><row><c r="A1"><v>5</v></c><c r="B1"/></row></sheetData></worksheet>',
     '<worksheet><!--head--><sheetData><row><c r="A1"><is><r><t>ʒ</t></r><r><t>東京</t></r></is></c><c r="B1"/></row></sheetData></worksheet>', [1,0,0]),
    ('<worksheet><sheetData><!--before--><row><c r="A1"/><c r="B1"><v>5</v></c></row></sheetData></worksheet>',
     '<worksheet><sheetData><!--before--><row><c r="A1"/><c r="B1"><v>18446744073709551616</v></c></row></sheetData></worksheet>', [0,1,1]),
]
tests = []
for before, after, path in cases:
    before = minidom.parseString(before).documentElement
    after = minidom.parseString(after).documentElement
    path_code = ",".join(map(str, path))
    tests.append(f"check({encode(before)},{encode(after)},[{path_code}],0x{revision(after,path)});")
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    main.write_text(prior["support"] + prior["revision"] + address + prior["includes"] + "use removal::*; use insertion::*;\n" + support +
                    f'#[path="{adapter.resolve()}"] mod probe;\n' + checks + "fn main(){" + "".join(tests) + "}")
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print("Actual paid replacement revision matches independent XML and survives every tested budget/cancellation boundary")
