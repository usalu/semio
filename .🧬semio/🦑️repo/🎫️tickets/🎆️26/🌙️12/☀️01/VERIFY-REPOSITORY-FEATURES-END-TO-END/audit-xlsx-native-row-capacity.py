"""🧪 Exercise actual native editing macro, default extent and producer row forwarding."""
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
editing = Path("✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing")
contract = (editing / "🦀️.rs").read_text()
macro = contract[contract.index("macro_rules! bounded_native_editing_editor"):contract.index('#[path = "🛠️tool-job-factories/🦀️.rs"]')]
trait = (editing / "🧰️editor-traits-and-retained-copies/🦀️.rs").read_text()
methods = trait[trait.index("    fn native_edit_maximum_work_items"):trait.index("    fn native_edit_mutations")]
factory = (editing / "🛠️tool-job-factories/🦀️.rs").read_text()
factory = factory[factory.index("pub fn build_bounded_native_edit_tool_job"):factory.index("pub fn bounded_native_edit_bounded_first_step_proofs")]
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
commands = next(p.read_text() for p in xlsx.rglob("🦀️.rs") if p.parent.name == "🎮️commands" and "pub fn xlsx_native_edit_work_items" in p.read_text())
capacity = commands[commands.index("pub fn xlsx_native_edit_work_items"):commands.index("//#region 🔖️OpBinaryCodec")]
shape = r'''
extern crate self as semio_plugin;
extern crate self as store;
mod os_store { pub mod one_item {
 pub const ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS:usize=2;
 pub const ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS:usize=65_536;
}}
mod kernel { pub struct InteractionState; }
mod __job {
 pub struct StepContext<'a>(pub std::marker::PhantomData<&'a ()>);
 pub type OriginalTurnFailure=crate::__value::ValueError;
}
mod __value {
 #[derive(Debug)]
 pub struct ValueError;
 pub enum ValueRefusalKind{InvariantViolated}
 impl ValueError{pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}
}
type ErasedToolJob=usize;
struct ArtifactToolPublicationContract {
 tool_id:&'static str,
 lanes:&'static[ArtifactToolPublicationLane],
}
enum ArtifactToolPublicationLane{Artifact}
struct Emit<M,C,D>(std::marker::PhantomData<(M,C,D)>);
struct Fault;
trait SnapshotEditingEditor {
 type Command;
 type Snapshot;
 type Mutation;
 type ConfigMutation;
 type DraftMutation;
 fn command_id(command:&Self::Command)->&'static str;
}
trait BoundedNativeEditingEditor:SnapshotEditingEditor+Sized {
 const NATIVE_TOOL_IDS:&'static[&'static str];
 const NATIVE_PUBLICATION_CONTRACTS:&'static[ArtifactToolPublicationContract];
 const NATIVE_PAYLOAD_SCHEMA:&'static str;
 const NATIVE_MAXIMUM_RAW_BYTES:usize=256;
 const NATIVE_MAXIMUM_WORK_ITEMS:usize=2;
 const NATIVE_CHECKPOINT_RESUME:bool=false;
 fn native_edit_encoded_size(command:&Self::Command)->Option<usize>;
 fn native_edit_mutations(command:&Self::Command,snapshot:&Self::Snapshot)->Result<Emit<Self::Mutation,Self::ConfigMutation,Self::DraftMutation>,Fault>;
 fn native_edit_work(tool:&'static str)->&'static str{tool}
}
struct EditorApp<E>(std::marker::PhantomData<E>);
trait App{type Command;}
impl<E:BoundedNativeEditingEditor> App for EditorApp<E>{type Command=E::Command;}
struct ArtifactOwnedToolJobRequest<A:App>{tool_id:String,command:A::Command}
mod retained_command{pub mod producer{
 use crate::*;
 pub fn admit_retained_tool_producer<A:App>(
  request:&mut Option<ArtifactOwnedToolJobRequest<A>>,output:&mut Option<usize>,_:&mut __job::StepContext<'_>,
  _:fn(&A::Command)->&'static str,_:usize,maximum_rows:usize,_:bool,work:impl FnOnce(&ArtifactOwnedToolJobRequest<A>)->&'static str,
 )->Result<bool,__job::OriginalTurnFailure>{
  assert_eq!(work(request.as_ref().unwrap()),request.as_ref().unwrap().tool_id);
  *output=Some(maximum_rows);
  Ok(true)
 }
}}
#[derive(Clone,Copy)]
struct Command(&'static str,usize);
fn size(command:&Command)->Option<usize>{Some(command.1)}
struct XlsxEditor;
struct DefaultEditor;
bounded_native_editing_editor!{
 editor:XlsxEditor, tools:["set-cell","create-array-formula"], payload_schema:"xlsx",
 reduce:|_command,_snapshot|{Ok(Emit(std::marker::PhantomData))},
 encoded_size:size, work_items:xlsx_native_edit_work_items,
}
bounded_native_editing_editor!{
 editor:DefaultEditor, tools:["set-cell"], payload_schema:"default",
 reduce:|_command,_snapshot|{Ok(Emit(std::marker::PhantomData))}, encoded_size:size,
}
fn check<E:BoundedNativeEditingEditor<Command=Command,Snapshot=()>>(command:Command,expected:usize){
 assert_eq!(E::native_edit_extent(&command,&(),&kernel::InteractionState),Some(expected));
 assert_eq!(E::native_edit_extent(&Command(command.0,257),&(),&kernel::InteractionState),None);
 let mut request=Some(ArtifactOwnedToolJobRequest::<EditorApp<E>>{tool_id:command.0.to_owned(),command});
 let mut output=None;
 assert!(build_bounded_native_edit_tool_job::<E>(&mut request,&mut output,&mut __job::StepContext(std::marker::PhantomData)).unwrap());
 assert_eq!(output,Some(expected));
}
fn main(){
 check::<XlsxEditor>(Command("create-array-formula",20),65_536);
 check::<XlsxEditor>(Command("set-cell",20),2);
 check::<DefaultEditor>(Command("set-cell",20),2);
 let mut request=Some(ArtifactOwnedToolJobRequest::<EditorApp<XlsxEditor>>{tool_id:"set-cell".to_owned(),command:Command("create-array-formula",20)});
 let mut output=None;
 assert!(build_bounded_native_edit_tool_job::<XlsxEditor>(&mut request,&mut output,&mut __job::StepContext(std::marker::PhantomData)).is_err());
 assert!(output.is_none());
 println!("Native XLSX factory and extent use the same array row ceiling; other tools retain their declared bound.");
}
'''
shape = shape.replace(" fn native_edit_mutations", methods + " fn native_edit_mutations", 1)
for editor in ("XlsxEditor", "DefaultEditor"):
    shape += (
        f"\nimpl SnapshotEditingEditor for {editor} {{"
        "type Command=Command; type Snapshot=(); type Mutation=(); type ConfigMutation=(); type DraftMutation=();"
        "fn command_id(command:&Command)->&'static str{command.0}}"
    )
with tempfile.TemporaryDirectory(prefix="native-row-capacity-", dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    source = root / "main.rs"
    binary = root / "law"
    source.write_text(macro + capacity + factory + shape)
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-Awarnings", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
