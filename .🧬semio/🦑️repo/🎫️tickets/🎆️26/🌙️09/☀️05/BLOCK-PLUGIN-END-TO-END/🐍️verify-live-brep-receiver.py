"""🧪 Run the live prepared-Pack BRep receiver against the rebuilt live Context graph."""
import json
from pathlib import Path
import os
import subprocess

editor = build / "semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
snapshot = build / "semio-s-artifact-stdio-semio-brep-snapshot/7acc4655eefb1c58/fingerprint/lib-semio_s_artifact_stdio_semio_brep_snapshot.json"
identities = {row[1]: row[3] for row in json.loads(editor.read_text())["deps"]}
identities.update({row[1]: row[3] for row in json.loads(snapshot.read_text())["deps"]})
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep"
original = (base / "🧬️schema/📸️snapshot/📥️original/🦀️.rs").read_text()
original = original.replace("pub fn is_ready(&self) -> bool { self.pending.is_none() && self.receiver.is_ready() }", "pub fn is_ready(&self) -> bool { self.pending.is_none() && self.receiver.is_ready() }\n    pub fn probe_assembling_record(&self) -> bool { self.receiver.assembling_record() }\n    pub fn probe_record_ready(&self) -> bool { self.receiver.record_is_ready() }")
original = original.replace("use crate::schema::snapshot::SemioBrepSnapshot;", "use semio_s_plugin_block_hubs::brep::SemioBrepSnapshot;")
original = original.replace("use store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving;", "use crate::native_snapshot::OriginalSnapshotRecordReceiving;")
codec = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs"
codec_text = codec.read_text()
boundary = codec_text.index("/// ✅️ Holds the completed snapshot")
(out / "native_snapshot.rs").write_text(codec_text[:boundary])
registry = build / "semio-os-store-codec-registry/3175a64bb5eeb033/fingerprint/lib-semio_os_store_codec_registry.json"
identities.update({row[1]: row[3] for row in json.loads(registry.read_text())["deps"]})
receiver = out / "original.rs"
if os.getenv("SEMIO_BREP_NO_PHASE"):
    original = original.replace("\n    pub fn probe_assembling_record(&self) -> bool { self.receiver.assembling_record() }\n    pub fn probe_record_ready(&self) -> bool { self.receiver.record_is_ready() }", "")
receiver.write_text(original)
pack = base / "🖼️assets/🧊️solid/🎒️.pack.semio"
main = out / "prepared-brep.rs"
main.write_text(r'''
use semio_framework_job::{Generation, OperationId, OriginalConstructionAdmission, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use semio_framework_job::close_original_effect_step;
use semio_s_plugin_block_hubs::brep::SemioBrepSnapshot;
#[path = "RECEIVER_PATH"] mod original;
#[path = "NATIVE_SNAPSHOT_PATH"] mod native_snapshot;
use original::OriginalBrepReceiving;
fn main() {
 let item_limit = std::env::var("SEMIO_BREP_DIAGNOSTIC_ITEMS").ok().map(|s| s.parse::<usize>().expect("finite diagnostic item limit")).unwrap_or(4096);
 let turns = item_limit;
 let byte_limit = std::env::var("SEMIO_BREP_DIAGNOSTIC_BYTES").ok().map(|s| s.parse::<usize>().expect("finite diagnostic byte limit")).unwrap_or(1 << 20);
 let stock = RetainedCloneGrant { maximum_items: item_limit, maximum_copy_bytes: byte_limit, maximum_capacity_bytes: byte_limit, maximum_release_bytes: byte_limit, maximum_depth: 128 };
 let pack = include_bytes!("PACK_PATH");
 let mut caller = OriginalJobFixtureCaller::admit(OperationId(921), Generation(1), stock, semio_framework_job::default_now_us, u64::MAX, if item_limit == 4096 && byte_limit == 1 << 20 { 1 << 24 } else { 1 << 30 });
 caller.retain_dispatch().unwrap();
 let mut decoder = OriginalJobDecodeOwner::empty();
 for _ in 0..4096 { if caller.turn(stock, |cx| Ok(decoder.admit_step(cx)?)).unwrap() { break; } }
 let mut admission = OriginalConstructionAdmission::default();
 let mut receiver = None;
 let limits = pack::PackLimits::default();
 let mut last_axes = String::new();
 let mut ready = false;
 let mut first_binding = None;
 for turn in 0..turns {
  let result = caller.turn_with_decoder(stock, &mut decoder, |cx| {
   cx.relieve_original_stock()?;
   if !admission.terminal_is_empty() || receiver.is_none() {
    if receiver.is_none() { OriginalBrepReceiving::admit(pack, limits.clone(), &mut admission, &mut receiver, cx)?; }
    else { admission.close_step(cx)?; }
    return Ok(false);
   }
   let active = receiver.as_mut().unwrap();
   active.advance(pack, cx)?;
   if first_binding.is_none() && !active.probe_assembling_record() { first_binding = Some(turn + 1); }
   if turn + 1 == turns { last_axes = cx.retained_axes_text(); }
   Ok(active.is_ready())
  });
  match result {
   Ok(true) => { assert_eq!(caller.stock(), stock, "decode changed original stock"); println!("prepared Pack receiver ready after {} turns; receipt {:?}; remaining {:?}", turn + 1, caller.cumulative_receipt(), caller.remaining_grant()); ready = true; break; }
   Ok(false) => {},
   Err(error) => { eprintln!("receiver error at turn {}: {:?}", turn + 1, error); std::process::exit(2); }
  }
 }
 eprintln!("generic record: assembled={}, generic slot ready={}, first binding turn={:?}", !receiver.as_ref().unwrap().probe_assembling_record(), receiver.as_ref().unwrap().probe_record_ready(), first_binding);
 assert_eq!(caller.stock(), stock, "decode changed original stock");
 let mut output = None;
 if ready {
  for _ in 0..4096 {
   if caller.turn_with_decoder(stock, &mut decoder, |cx| receiver.as_mut().unwrap().take(&mut output, cx)).unwrap() { break; }
  }
  assert_eq!(caller.stock(), stock, "snapshot take changed original stock");
  println!("snapshot taken; receipt {:?}; remaining {:?}", caller.cumulative_receipt(), caller.remaining_grant());
  let actual = output.as_ref().expect("funded snapshot handback");
  // The cold oracle is independent of the receiving Source and is allocated only after decoding ends.
  let expected = <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).expect("cold reference decode");
  assert_eq!(actual, &expected, "typed receiver differs from the exact Pack snapshot");
  drop(expected);
 }
 // The decode event remains unchanged; issue a separate terminal-only event for closure.
 caller.fund_fuel(1 << 24);
 if std::env::var_os("SEMIO_BREP_RESERVED_CLEANUP").is_none() {
  let mut cx = caller.lend_refreshed_context();
  semio_framework_job_context::testkit::issue_initiating_event(&mut cx, stock).unwrap();
  let fuel = cx.fuel_remaining();
  drop(cx);
  caller.settle_lent_fuel(fuel);
 }
 let mut close_note = String::new();
 for turn in 0..4096 {
  if receiver.as_ref().unwrap().terminal_is_empty() { break; }
  caller.turn_with_decoder(stock, &mut decoder, |cx| {
   let result = cx.with_original_retirement(|cx| receiver.as_mut().unwrap().close_step(cx))?;
   if turn == 4095 { close_note = format!("{result:?}; {}", cx.retained_axes_text()); }
   Ok(())
  }).unwrap();
 }
 assert!(receiver.as_ref().unwrap().terminal_is_empty(), "receiver did not close: demand {:?}, remaining {:?}, receipt {:?}, fuel {}, last {}", receiver.as_ref().unwrap().close_demand(stock.maximum_copy_bytes), caller.remaining_grant(), caller.cumulative_receipt(), caller.fuel_remaining(), close_note);
 drop(receiver.take());
 if let Some(actual) = output.take() {
  let mut retirement = ControlledRetirement::retain(actual);
  for _ in 0..4096 {
   if retirement.terminal_is_empty() { break; }
   caller.turn_with_decoder(stock, &mut decoder, |cx| cx.with_original_retirement(|cx| {
    let body = cx.retained_grant().maximum_copy_bytes;
    let demand = retirement.next_demand(body)?;
    close_original_effect_step(cx, demand, |effect| retirement.step(body, effect)).map(|_| ())
   })).unwrap();
  }
  assert!(retirement.terminal_is_empty(), "snapshot did not retire");
 }
 for _ in 0..4096 {
  if decoder.terminal_is_empty() { break; }
  caller.turn(stock, |cx| cx.with_original_retirement(|cx| decoder.close_on_source(cx).map(|_| ()))).unwrap();
 }
 assert!(decoder.terminal_is_empty(), "decoder did not close");
 println!("before fixture retirement; receipt {:?}; remaining {:?}", caller.cumulative_receipt(), caller.remaining_grant());
 let released = caller.retire(stock);
 if !ready { eprintln!("receiver not ready after {turns} turns; axes {last_axes}; paid close root release {released} bytes"); std::process::exit(1); }
 println!("typed Pack matches cold decode; receiver, snapshot, decoder and fixture retired (root release {released} bytes)");
}
'''.replace("RECEIVER_PATH", str(receiver)).replace("NATIVE_SNAPSHOT_PATH", str(out / "native_snapshot.rs")).replace("PACK_PATH", str(pack)))
if os.getenv("SEMIO_BREP_NO_PHASE"):
    text = main.read_text().replace(" let mut first_binding = None;\n", "")
    text = text.replace("   if first_binding.is_none() && !active.probe_assembling_record() { first_binding = Some(turn + 1); }\n", "")
    text = text.replace(' eprintln!("generic record: assembled={}, generic slot ready={}, first binding turn={:?}", !receiver.as_ref().unwrap().probe_assembling_record(), receiver.as_ref().unwrap().probe_record_ready(), first_binding);\n', "")
    main.write_text(text)
command = ["rustc", "--edition=2021", "--crate-name", "prepared_brep", str(main), "-L", f"dependency={deps}", "-L", f"dependency={out}"]
for alias in ["semio_framework_job", "semio_framework_job_context", "semio_framework_value", "semio_framework_value_native_owned", "semio_framework_dsl_record", "semio_os_kernel", "semio_s_plugin_block_hubs", "semio_framework_pack", "protocol", "semio_os_semio", "semio_framework_value_native_decoding_loan"]:
    target_alias = "pack" if alias == "semio_framework_pack" else alias
    fingerprint = by_alias[alias] if alias in by_alias else index[identities[target_alias]]
    if alias == "semio_framework_job":
        fingerprint = job
    artifact = rebuilt.get(fingerprint) or cached(fingerprint)
    command += ["--extern", f"{target_alias}={artifact}"]
    if fingerprint not in rebuilt and artifact.with_suffix(".rmeta").is_file():
        command += ["--extern", f"{target_alias}={artifact.with_suffix('.rmeta')}"]
compile_environment = {**os.environ, "RUSTC_BOOTSTRAP": "1"}
subprocess.run([*command, "-Zno-parallel-backend", "-Zthreads=1", "-Cdebuginfo=0", "-o", str(out / "prepared-brep")], env=compile_environment, check=True)
subprocess.run([str(out / "prepared-brep")], check=True)
