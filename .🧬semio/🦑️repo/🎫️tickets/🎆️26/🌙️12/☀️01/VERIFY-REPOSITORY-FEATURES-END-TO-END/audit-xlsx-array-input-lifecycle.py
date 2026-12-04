"""🧪 Exercise actual XLSX input phases and cancellation with a shaped source context."""
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
editor = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/🦀️.rs").parents[2]
range_path = editor.parent / "🧬️schema/💡️inferences/🧮️array-formula/📐️range/🦀️.rs"
common = (ticket / "xlsx-live-source-owner-harness.py").read_text().split("header=r'''", 1)[1].split("\n'''", 1)[0]
common = common.replace("pub mod mutations{", "pub mod inferences{pub mod array_formula{pub use crate::range::ArrayRangeCursor;}}pub mod mutations{", 1)
common = common.replace("pub enum InteractiveJobCloseStep{Progress}", "pub enum InteractiveJobCloseStep{Progress,Complete{progress:RetainedCloneProgress}}")
common = common.replace("Progress,Complete{progress:RetainedCloneProgress}", "Progress,Complete{progress:RetainedCloneProgress},Pending{progress:RetainedCloneProgress}")
common = re.sub(r"^pub mod retirement\{.*\n", "", common, flags=re.MULTILINE)
common = common.replace("#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress", "#[derive(Default,Clone,Copy,PartialEq,Eq)] pub struct RetainedCloneProgress")

extra = f'''
extern crate self as semio_s_artifact_stdio_contract;
pub mod editing {{ pub enum SnapshotEditingCommand<C> {{ Native(C), Edit(()) }} }}
const XLSX_MAX_COLUMN: u32 = 16383;
const XLSX_MAX_ROW: u32 = 1048576;
#[path = "{range_path.resolve().as_posix()}"] mod range;
'''
extra += """
impl Effect {
    fn maximum_work_units(&self)->u64 { 4096 }
}
impl StepContext<'_> {
    fn retained_progress(&self)->RetainedCloneProgress { RetainedCloneProgress{ copied_bytes:self.charged,..Default::default() } }
    fn with_original_retirement<T>(&mut self,f:impl FnOnce(&mut Self)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure> {
        self.retiring=true; f(self)
    }
}
pub use app_testing as artifact_app_laws;
pub mod app_testing {
    use super::*;
    pub struct OriginalWorkFixture;
    impl OriginalWorkFixture {
        pub fn new()->Self { Self }
        pub fn stock()->usize { usize::MAX }
        pub fn turn<T>(&mut self,copy:usize,f:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure> {
            self.work_turn(copy,1,f)
        }
        pub fn work_turn<T>(&mut self,copy:usize,fuel:u64,f:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure> {
            f(&mut StepContext{identity:1,funded:true,copy,capacity:usize::MAX,release:usize::MAX,items:1,fuel,charged:0,retiring:false,reject:false,marker:std::marker::PhantomData})
        }
        pub fn retire_owned<T>(&mut self, _:T, _:usize) {}
        pub fn finish(self) {}
    }
}
"""
codec = (editor / "🎮️commands/🦀️.rs").read_text()
a = codec.index("pub enum XlsxEditorCommand")
b = codec.index("\n#[path", a)
command = codec[a:b]
owner = editor / "📨️array-input"
def fragment(path):
    code = path.read_text()
    code = re.sub(r"^//!.*\n", "", code, flags=re.MULTILINE)
    code = re.sub(r"^#\[value.*\n", "", code, flags=re.MULTILINE)
    code = code.replace(", semio_framework_value::RetireOwned", "")
    return code.replace("#[derive(semio_framework_value::RetireOwned)]\n", "")
root = fragment(owner / "🦀️.rs")
root = re.sub(r'^#\[path = ".*"\]\n(?:pub )?mod (\w+);', lambda m:
    f"pub mod {m[1]} {{\n" + fragment({
        "formula": owner / "🧮️formula/🦀️.rs",
        "validation": owner / "🔎️validation/🦀️.rs",
        "lifecycle": owner / "♻️lifecycle/🦀️.rs",
    }[m[1]]).split("#[cfg(test)]")[0] + "\n}", root, flags=re.MULTILINE)
source = (editor / "🧪️tests/🔬️unit/🦀️.rs").read_text()
law = source[source.index("#[test]\nfn retained_array_input_delivers_then_retires_its_original_owners"):]
law = law[:law.index("\n}") + 2].replace("use super::array_input", "use crate::array_input")

common = re.sub(r"pub struct WorksheetAddressCursor(?:;|\{marker:u8\})", "#[derive(Default)] pub struct WorksheetAddressCursor { turns:usize }", common)
common = common.replace("pub use crate::WorksheetAddressCursor;", "pub use crate::{WorksheetAddressCursor, WorksheetDiscoveryStatus};")
lookup = fragment(editor / "🎮️commands/🔎️lookup/🦀️.rs")
lookup = re.sub(r'^#\[path = ".*"\]\npub mod (?:cursor|ingress|scratch|authority|discovery);\n', "", lookup, flags=re.MULTILINE)
extra += """
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetDiscoveryStatus { Revision, Address }
impl WorksheetAddressCursor {
    fn discover(&mut self, _: &Arc<XlsxSnapshot>, sheet: &str, copy:usize) -> Result<(usize,usize,WorksheetDiscoveryStatus),&'static str> {
        assert_eq!(sheet,"Schrödinger"); assert!(copy>=4); self.turns+=1;
        if self.turns==1 { Ok((1,0,WorksheetDiscoveryStatus::Address)) }
        else { Ok((0,0,WorksheetDiscoveryStatus::Revision)) }
    }
}
pub mod retained_source {
    use super::*;
    pub struct OriginalWorksheetRead(pub Arc<XlsxSnapshot>, pub OriginalSourceBinding, pub bool);
    impl OriginalWorksheetRead {
        pub fn snapshot(&self)->&XlsxSnapshot{self.0.as_ref()}
        pub fn matches_turn(&self,cx:&StepContext<'_>)->bool{self.1.matches(cx)}
        pub fn current(&self)->bool{self.2}
        pub fn has_read(&self)->bool{self.2}
        pub fn matches(&self,_:u64,_:[u8;32],owner:&Arc<XlsxSnapshot>)->bool{self.2&&Arc::ptr_eq(&self.0,owner)}
        pub fn lease(&self)->Option<(usize,u16,u64)>{self.2.then_some((7,0,1))}
        pub fn begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}
        pub fn begin_close(&mut self,out:&mut Option<WorksheetReadRetirement>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
            if !self.matches_turn(cx)||!cx.retiring{return Err(OriginalTurnFailure)}
            crate::array_input::paid_input_step(cx,Self::begin_close_demand(),1,||{ self.2=false;*out=Some(WorksheetReadRetirement(true)); })
        }
    }
    #[derive(Default)] pub struct WorksheetReadCapture(bool);
    impl WorksheetReadCapture {
        pub fn prepared(&self)->bool{self.0}
        pub fn next_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}
        pub fn close_demand(&self)->RetirementDemand{ self.next_demand() }
        pub fn prepare(&mut self,_:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
            crate::array_input::paid_input_step(cx,self.next_demand(),1,||self.0=true)
        }
        pub fn take(&mut self,_:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,_:u64,_:[u8;32],owner:&Arc<XlsxSnapshot>,out:&mut Option<OriginalWorksheetRead>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
            let binding=OriginalSourceBinding::borrow(cx);
            crate::array_input::paid_input_step(cx,self.next_demand(),1,||{
                self.0=false;*out=Some(OriginalWorksheetRead(Arc::clone(owner),binding,true));
            })
        }
        pub fn cancel(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
            crate::array_input::paid_input_step(cx,self.close_demand(),1,||self.0=false)
        }
    }
    pub struct WorksheetReadRetirement(bool);
    impl WorksheetReadRetirement {
        pub fn demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(OriginalWorksheetRead::begin_close_demand())}
        pub fn close_step(&mut self,_:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{self.0=false;Ok(InteractiveJobCloseStep::Progress)}
        pub fn is_empty(&self)->bool{!self.0}
    }
}
"""
ingress = fragment(editor / "🎮️commands/🔎️lookup/ingress.rs")
lookup += """
pub mod cursor {
    use crate::{*, retained_source::OriginalWorksheetRead};
    pub struct WorksheetCursorBirth(Option<usize>);
    impl WorksheetCursorBirth {
        pub fn new(_:OriginalSourceBinding,_:(usize,u16,u64),_:&Arc<XlsxSnapshot>)->Self{Self(None)}
        pub fn demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}}
        pub fn advance(&mut self,_:&OriginalWorksheetRead,_:&Arc<XlsxSnapshot>,out:&mut Option<Box<WorksheetAddressCursor>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
            crate::array_input::paid_input_step(cx,self.demand(),1,||{
                let cursor=Box::new(WorksheetAddressCursor::default());
                self.0=Some(std::ptr::from_ref(cursor.as_ref()) as usize);*out=Some(cursor);
            })
        }
        pub fn issued_read_matches(&self,read:&OriginalWorksheetRead)->bool{read.has_read()}
        pub fn published_cursor_matches(&self,cursor:&WorksheetAddressCursor)->bool{self.0==Some(std::ptr::from_ref(cursor) as usize)}
        pub fn close_demand(&self,_:&XlsxSnapshot)->Result<RetirementDemand,ValueError>{Ok(self.demand())}
        pub fn close_step(&mut self,_:&XlsxSnapshot,_:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{Ok(InteractiveJobCloseStep::Progress)}
        pub fn terminal_is_empty(&self)->bool{true}
    }
    pub fn worksheet_cursor_close_demand(_:&Option<Box<WorksheetAddressCursor>>,_:&XlsxSnapshot)->Result<RetirementDemand,ValueError>{
        Ok(RetirementDemand{copy_bytes:1,depth:1,..Default::default()})
    }
    pub fn retire_worksheet_cursor(out:&mut Option<Box<WorksheetAddressCursor>>,_:&XlsxSnapshot,_:OriginalSourceBinding,_:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        out.take();Ok(InteractiveJobCloseStep::Progress)
    }
}
""" + "\npub mod ingress {\n" + ingress + "\n}\n"
law += """
#[test]
fn original_input_and_worksheet_ingress_close_at_every_frontier() {
    use lookup::ingress::{ArrayWorksheetIngress,ArrayWorksheetIngressStep as S,WorksheetLookupOwners};
    let owner=Arc::new(XlsxSnapshot{value:3});
    let operation=Operation{generation:1,canonical_base_revision:[4;32]};
    let source=ArtifactCommandSnapshotRead{original:None,operation:&operation,source:Some(OriginalSourceBinding(1))};
    for cut in 0..64 {
        let mut fixture=app_testing::OriginalWorkFixture::new();
        let stock=app_testing::OriginalWorkFixture::stock();
        let mut ingress=ArrayWorksheetIngress::default();
        let mut owners=WorksheetLookupOwners::default();
        let mut command=editing::SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula {
            sheet_name:"Schrödinger".into(),range:"B2:B4".into(),value:"=2".into(),
        });
        if cut>0 {assert!(!fixture.turn(stock,|cx|ingress.receive(&mut command,cx)).unwrap());}
        if cut>1 {assert!(fixture.turn(stock,|cx|ingress.receive(&mut command,cx)).unwrap());}
        let mut ready=false;
        for _ in 2..cut {
            let quote=ingress.demand(&owners,stock).unwrap();
            if quote.copy_bytes!=0 {
                assert_eq!(fixture.turn(quote.copy_bytes-1,|cx|ingress.advance(&source,&owner,&mut owners,cx)).unwrap(),S::Waiting);
            }
            if fixture.turn(quote.copy_bytes,|cx|ingress.advance(&source,&owner,&mut owners,cx)).unwrap()==S::Ready{
                ready=true;break;
            }
        }
        if cut==63 {assert!(ready);}
        if ready {
            let foreign=Arc::new(XlsxSnapshot{value:3});
            assert!(fixture.turn(stock,|cx|ingress.advance(&source,&foreign,&mut owners,cx)).is_err());
            let mut in_flight=std::mem::take(&mut owners);
            assert!(!ingress.terminal_is_empty(&owners));
            assert!(ingress.close_demand(&owners,stock).is_err());
            assert!(fixture.turn(stock,|cx|cx.with_original_retirement(|current|ingress.close_step(&mut owners,current))).is_err());
            std::mem::swap(&mut in_flight,&mut owners);
            let mut formula=None;
            assert!(fixture.turn(stock,|cx|ingress.take_formula(&mut formula,cx)).unwrap());
            assert_eq!(formula.as_deref(),Some("2"));
        }
        for _ in 0..20 {
            if ingress.terminal_is_empty(&owners){break;}
            let quote=ingress.close_demand(&owners,stock).unwrap();
            assert!(quote.depth>0);
            fixture.turn(stock,|cx|cx.with_original_retirement(|current|ingress.close_step(&mut owners,current))).unwrap();
        }
        assert!(ingress.terminal_is_empty(&owners));
    }
}

#[test]
fn long_formula_accepts_one_byte_plus_offset_entry() {
    use crate::{array_input::lifecycle::{ArrayInputStatus, RetainedArrayInput},editing::SnapshotEditingCommand};
    let mut fixture=app_testing::OriginalWorkFixture::new();
    let stock=app_testing::OriginalWorkFixture::stock();
    let expression="1".repeat(256);
    let mut command=SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula {
        sheet_name:"Schrödinger".into(),range:"B2:B4".into(),value:format!("={expression}"),
    });
    let mut input=RetainedArrayInput::new(OriginalSourceBinding(1));
    assert!(fixture.turn(stock,|cx|input.receive(&mut command,cx)).unwrap());
    for _ in 0..1024 {
        if input.ready_bounds().is_some(){break}
        let quote=input.work_demand(stock).unwrap();
        if quote.copy_bytes==std::mem::size_of::<usize>()+1{
            let progress=fixture.turn(quote.copy_bytes,|cx|{
                let step=input.advance(cx)?;
                assert_eq!(cx.retained_progress().copied_bytes,quote.copy_bytes);
                Ok(step)
            }).unwrap();
            assert!(matches!(progress,ArrayInputStatus::Ready(_)|ArrayInputStatus::Pending));
        } else {
            fixture.turn(quote.copy_bytes,|cx|input.advance(cx)).unwrap();
        }
    }
    assert!(input.ready_bounds().is_some());
    let mut result=None;
    assert!(fixture.turn(stock,|cx|input.take_formula(&mut result,cx)).unwrap());
    assert_eq!(result.as_deref(),Some(expression.as_str()));
    while !input.terminal_is_empty(){
        fixture.turn(stock,|cx|cx.with_original_retirement(|current|input.close_step(current))).unwrap();
    }
}

#[test]
fn original_lookup_preserves_the_outcome_on_refused_settlement() {
    use crate::{array_input::lifecycle::{ArrayInputStatus, RetainedArrayInput}, editing::SnapshotEditingCommand, lookup::{WorksheetLookupOutcome, advance_worksheet_lookup, worksheet_lookup_demand}, retained_source::OriginalWorksheetRead};
    let mut fixture=app_testing::OriginalWorkFixture::new();
    let stock=app_testing::OriginalWorkFixture::stock();
    let source=OriginalSourceBinding(1);
    let mut input=RetainedArrayInput::new(source);
    let mut command=SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula {
        sheet_name:"Schrödinger".into(), range:"B2:B4".into(), value:"=1".into(),
    });
    let owner=Arc::new(XlsxSnapshot{value:3});
    let read=OriginalWorksheetRead(Arc::clone(&owner),source,true);
    let mut cursor=WorksheetAddressCursor::default();
    let mut output=None;
    fixture.work_turn(stock,1,|cx| input.receive(&mut command,cx)).unwrap();
    let mut ready=false;
    for _ in 0..64 {
        if matches!(fixture.work_turn(stock,1,|cx|input.advance(cx)).unwrap(),ArrayInputStatus::Ready(_)) {ready=true;break;}
    }
    assert!(ready);
    let foreign=Arc::new(XlsxSnapshot{value:3});
    assert!(fixture.work_turn(stock,1,|cx|advance_worksheet_lookup(&mut cursor,&read,&foreign,&input,&mut output,cx)).is_err());
    let quote=worksheet_lookup_demand().copy_bytes;
    assert!(!fixture.work_turn(quote-1,1,|cx|advance_worksheet_lookup(&mut cursor,&read,&owner,&input,&mut output,cx)).unwrap());
    assert_eq!(cursor.turns,0);
    assert!(fixture.work_turn(quote,1,|cx|advance_worksheet_lookup(&mut cursor,&read,&owner,&input,&mut output,cx)).unwrap());
    assert_eq!(output.take(),Some(WorksheetLookupOutcome::Step(WorksheetDiscoveryStatus::Address)));
    assert!(fixture.work_turn(quote,1,|cx|{
        cx.reject=true;
        advance_worksheet_lookup(&mut cursor,&read,&owner,&input,&mut output,cx)
    }).is_err());
    assert_eq!(output,Some(WorksheetLookupOutcome::Step(WorksheetDiscoveryStatus::Revision)));
    for _ in 0..12 {
        if input.terminal_is_empty(){break;}
        fixture.turn(stock,|cx|cx.with_original_retirement(|current|input.close_step(current))).unwrap();
    }
    assert!(input.terminal_is_empty());
}
"""
with tempfile.TemporaryDirectory(prefix="array-input-lifecycle-", dir=ticket / "🗑️generated") as work:
    place = Path(work)
    src = place / "law.rs"
    src.write_text(common + extra + command + "\nmod array_input {\n" + root + "\n}\nmod lookup {\n" + lookup + "\n}\n" + law, encoding="utf-8")
    executable = place / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([shutil.which("rustc"), "--edition=2021", "--test", "-Awarnings", str(src), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable)], check=True, timeout=10)
