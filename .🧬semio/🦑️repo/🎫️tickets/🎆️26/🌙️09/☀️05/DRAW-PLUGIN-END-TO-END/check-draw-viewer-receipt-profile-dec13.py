"""🖼️ Feed real Draw Viewer output through the stable paired native parser."""
from pathlib import Path
from unittest.mock import patch
import os
import sys
from tempfile import TemporaryDirectory

ticket = Path(__file__).resolve().parent
name = "layers-256.json" if "--scale" in sys.argv else "layers.json"
captured = ticket / "🗑️generated/draw-wire-capture-dec13" / name
assert captured.is_file()
from hashlib import sha256
from zipfile import ZipFile
if "--scale" in sys.argv:
    assert sha256(captured.read_bytes()).hexdigest()=="452ff7621a995614b04d4756e5b1ce25707da6027776085b60f24ebe60fde0e8"
with ZipFile(ticket / "🗑️generated/wgpu-canvas-typed-field-receipts-dec13.zip") as stage:
    name=next(n for n in stage.namelist() if n.startswith("tree/") and n.endswith("🧺️typed-layers/🦀️.rs"))
    assert stage.read(name)==(ticket / "canvas-typed-layer-read-receipt-dec13.rs").read_bytes()+(ticket / "canvas-typed-layer-status-dec13.rs").read_bytes()
os.environ["DRAW_VIEWER_LAYER_WITNESS"] = str(captured)
source = ticket / "check-canvas-paired-native-dec13.py"
body = source.read_text().replace("'--nocapture','paired_'","'--nocapture','paired_draw_viewer_wire_conformance'")
read_text = Path.read_text

def insert_once(text, anchor, replacement):
    assert text.count(anchor) == 1, anchor
    return text.replace(anchor, replacement, 1)

def instrumented_read(path, *args, **kwargs):
    text = read_text(path, *args, **kwargs)
    if path == ticket / "canvas-typed-layer-sequence-dec13.rs":
        return text if "--baseline" in sys.argv else read_text(ticket / "canvas-typed-layer-profile-dec13.rs", *args, **kwargs)
    if path == ticket / "check-canvas-record-parser-reuse-dec13.py":
        return insert_once(text, 'libdir=generated/"json-restart-lib"', f'libdir=Path({str(scratch / "parser")!r})')
    if path != ticket / "check-canvas-paired-native-dec13.rs":
        return text
    start = text.index("#[test]\nfn paired_stable_owner_paid_birth_turns_and_release")
    stop = text.index("\n#[test]", start + len("#[test]"))
    case = text[start:stop].replace("paired_stable_owner_paid_birth_turns_and_release",
                                   "paired_draw_viewer_wire_conformance", 1)
    anchor = 'let mut source=Some("[{\\"id\\":\\"base\\"}]".to_string());let mut overlay=None;'
    observed = """let raw = std::fs::read_to_string(std::env::var("DRAW_VIEWER_LAYER_WITNESS").unwrap()).unwrap();
 let ordinary: Vec<CanvasLayer> = serde_json::from_str(&raw).unwrap();
 assert!(!ordinary.is_empty());
 let mut source=Some(raw);let mut overlay=None;"""
    case = insert_once(case, anchor, observed)
    case = insert_once(case, "for _ in 0..100000 {\n  job.turn_with_decoder", "for _ in 0..100000 {\n  let stock_before=job.remaining_grant().maximum_copy_bytes;\n  job.turn_with_decoder")
    case = insert_once(case, "  }).unwrap();\n  if matches!(owner.as_ref().unwrap().status()", "  }).unwrap();\n  typed_sequence::note_stock(stock_before-job.remaining_grant().maximum_copy_bytes);\n  if matches!(owner.as_ref().unwrap().status()")
    case = insert_once(case, "job.turn_with_decoder(STOCK,&mut decoder,|cx|{\n   let mut outcome=None;", "job.turn_with_decoder(STOCK,&mut decoder,|cx|{\n   let before=cx.retained_progress();let birth_delta=cx.original_birth_baseline().1.copied_bytes.saturating_sub(lifetime.maximum_copy_bytes-stock_before);let mut outcome=None;")
    case = insert_once(case, "outcome.unwrap().into_result()?;cx.settle_receiving_scope()?;Ok(())", "outcome.unwrap().into_result()?;cx.settle_receiving_scope()?;typed_sequence::note_outer(before,cx.retained_progress());typed_sequence::note_birth(birth_delta);Ok(())")
    case = insert_once(case, "let mut job=caller();let mut decoder=job.admitted_decoder();", """let lifetime = RetainedCloneGrant {
  maximum_items: 1 << 22, maximum_copy_bytes: 1 << 34, maximum_capacity_bytes: 1 << 24,
  maximum_release_bytes: 1 << 24, maximum_depth: 128,
 };
 let mut job = OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(100), semio_framework_job::Generation(9), lifetime, || Some(0), u64::MAX, 1 << 28);
 let mut decoder=job.admitted_decoder();""")
    case = insert_once(case, "CanvasRecordLayout::LayerArray,128,2,e", "CanvasRecordLayout::LayerArray,128,1024,e")
    case = insert_once(case, " for _ in 0..100000 {\n  let stock_before=job.remaining_grant().maximum_copy_bytes;\n  job.turn_with_decoder", """ let began = std::time::Instant::now();
 let mut turns = 0;
 for _ in 0..100000 {
  turns += 1;
  let stock_before=job.remaining_grant().maximum_copy_bytes;
  job.turn_with_decoder""")
    start = case.index(" job.turn(STOCK,|cx|", case.index(" assert_eq!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Ready);"))
    stop = case.index(" assert_eq!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Closed);", start)
    case = case[:start] + """ let typed = job.turn(STOCK, |cx| {
  let (result, work) = cx.with_original_effect(STOCK, |_, effect| owner.as_mut().unwrap().take_ready_original(effect))?.unwrap();
  let (layers, progress) = result?.unwrap();
  receive_original_retained_work::<ValueError>(cx, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work })?;
  Ok(layers)
 }).unwrap();
 assert_eq!(typed.len(), ordinary.len());
 typed_sequence::print_profile();typed_sequence::print_outer();typed_sequence::print_stock();typed_sequence::print_birth();
 println!("RECEIVING_SIZES native_frame={} authority={} action={} failure={} scope={}",std::mem::size_of::<NativeReceivingEffect<OriginalRetirementFailure>>(),std::mem::size_of::<OriginalEffectAuthority<crate::paired_helper::CanvasSequenceProducer>>(),std::mem::size_of::<semio_framework_value_native_owned::OriginalEffectAction<RetainedCloneStep,OriginalRetirementFailure>>(),std::mem::size_of::<OriginalRetirementFailure>(),std::mem::size_of::<semio_framework_job::OriginalNativeReceivingOutcome>());
 let remaining = job.remaining_grant();
 println!("VIEWER_TYPED records={} turns={turns} elapsed_us={} copy_receipts={} allocated_receipts={}",
          typed.len(),began.elapsed().as_micros(),lifetime.maximum_copy_bytes - remaining.maximum_copy_bytes,
          lifetime.maximum_capacity_bytes - remaining.maximum_capacity_bytes);
 for (actual, expected) in typed.iter().zip(&ordinary) {
  assert_eq!(actual.id, expected.id);
  assert_eq!(actual.role, expected.role);
  assert_eq!(actual.groups, expected.groups);
  assert_eq!(actual.transform, expected.transform);
  assert_eq!(actual.segments, expected.segments);
  assert_eq!(actual.image.as_ref().map(|image| &image.asset_id), expected.image.as_ref().map(|image| &image.asset_id));
 }
 drop(typed);
""" + case[stop:]
    return text + "\n" + case + "\n" + read_text(ticket / "check-canvas-typed-receipt-window-dec13.rs")

with TemporaryDirectory(prefix="dw-parser-", dir=ticket / "🗑️generated") as directory:
    scratch = Path(directory)
    body = insert_once(body, "binary=out/'canvas-paired-native-test';rsp=out/'canvas-paired-native.rsp'",
                       f"binary=Path({str(scratch / 'tests')!r});rsp=Path({str(scratch / 'tests.rsp')!r})")
    with patch.object(Path, "read_text", instrumented_read):
        exec(compile(body, str(source), "exec"), {"__name__": "__main__", "__file__": str(source)})
