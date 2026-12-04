"""🧪 Exercise paid cancellation before the normal metadata producer enters native Work."""
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).parent
fixture = ticket / "audit-xlsx-capture-metadata.py"
prefix, marker, _ = fixture.read_text().partition('main=r"""')
assert marker
shape = {"__file__": str(fixture)}
exec(compile(prefix, str(fixture), "exec"), shape)
transfer = "out:&mut Option<P>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome"
assert shape["header"].count(transfer) == 1
shape["header"] = shape["header"].replace(transfer, transfer.replace(",_:&mut", ",effect:&mut"))
placement = "*out=Some(slot.take().unwrap().producer);"
assert shape["header"].count(placement) == 1
shape["header"] = shape["header"].replace(placement, "assert!(effect.performed(1).unwrap());" + placement)
main = r"""
fn main() {
 use capture_metadata::{WorksheetMetadataDrive,WorksheetMetadataDriveStatus};
 use capture_receiver::{WorksheetCaptureMetadata,WorksheetCaptureReceiver};
 use schema::diff::retained_children_clone::RetainedXmlChildrenClone;
 let sources=commit_sources::WorksheetCommitSources(9);
 let mut receiver=WorksheetCaptureReceiver::default();
 let mut clone=Some(RetainedXmlChildrenClone{parent:9,calls:0});
 receiver.begin(&sources,&mut clone,&mut effect(1,10,true)).result.unwrap().unwrap();
 let mut drive=WorksheetMetadataDrive::default();
 let mut control=NativeDecodeControl{turn:Some(retained_clone::OriginalSourceTurnIdentity(1)),_l:PhantomData};
 assert_eq!(drive.advance(WorksheetCaptureMetadata::Bind,&mut receiver,&mut control,10,&mut effect(1,10,true)).unwrap().status,WorksheetMetadataDriveStatus::Progress);
 assert!(drive.control_selected().unwrap());
 for work in [1,2,1] {
  let quote=drive.cancel_unstarted_quote().unwrap();
  assert_eq!(quote.1,work);
  assert!(drive.cancel_unstarted(&mut receiver,&mut effect(2,10,true)).result.is_err());
  let denied=drive.cancel_unstarted(&mut receiver,&mut effect(1,10,false));
  assert_eq!(denied.work,0);
  assert!(denied.result.unwrap().is_none());
  assert_eq!(drive.cancel_unstarted_quote().unwrap(),quote);
  let settled=drive.cancel_unstarted(&mut receiver,&mut effect(1,work,true));
  assert_eq!(settled.work,u128::from(work));
  assert!(settled.result.unwrap().is_some());
 }
 assert!(drive.terminal_is_empty());
 assert!(!receiver.metadata_post_pending());
 receiver.close_local(&sources,&mut effect(1,10,true)).result.unwrap().unwrap();
 let mut accepted=false;
 receiver.handback(&sources,&mut clone,&mut accepted,&mut effect(1,10,true)).result.unwrap().unwrap();
 assert!(receiver.terminal_is_empty()&&clone.is_some()&&!accepted);
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / "cancel.rs"
    binary = Path(work) / "cancel"
    source.write_text(shape["header"] + "\nmod capture_receiver{\n" + shape["receiver"] + "\n}\nmod capture_metadata{\n" + shape["metadata"] + "\n}\n" + main)
    subprocess.run(["rustc", "--edition=2021", "-A", "warnings", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual metadata producer passed all three paid cancellation frontiers, denied grants, foreign Source rejection and clone return")
