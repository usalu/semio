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
original = original.replace("use crate::schema::snapshot::SemioBrepSnapshot;", "use semio_s_plugin_block_hubs::brep::SemioBrepSnapshot;")
original = original.replace("use store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving;", "use crate::native_snapshot::OriginalSnapshotRecordReceiving;")
original = original.replace("<SemioBrepSnapshot as pack::snapshot::ArtifactDsl>", "<SemioBrepSnapshot as old_pack::snapshot::ArtifactDsl>")
codec = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs"
codec_text = codec.read_text()
boundary = codec_text.index("/// ✅️ Holds the completed snapshot")
codec_text = codec_text[:boundary]
if os.getenv("SEMIO_BREP_NESTED_CUT"):
    needle = '  match native.source_witness(){Ok(witness)=>self.binding.as_mut().expect("nested selection requires binding").advance_nested'
    assert needle in codec_text
    codec_text = codec_text.replace(needle, '  if !crate::NESTED_CUT.swap(true,std::sync::atomic::Ordering::SeqCst) { crate::TEST_CLOCK.store(200,std::sync::atomic::Ordering::SeqCst); for _ in 0..8192 { if native.checkpoint().is_err(){break} } }\n' + needle, 1)
if os.getenv("SEMIO_BREP_RECORD_CUT"):
    needle = 'return record.advance(source,native,&mut effect.nested(child),work).result'
    assert needle in codec_text
    codec_text = codec_text.replace(needle, 'crate::NESTED_CUT.store(true,std::sync::atomic::Ordering::SeqCst);'+needle, 1)
if os.getenv("SEMIO_BREP_BATCH_TRACE"):
    begin=codec_text.index("pub fn step_scoped_local_batch")
    end=codec_text.index(" fn step_local_batch_bounded",begin)
    batch=codec_text[begin:end]
    batch=batch.replace('  let start=native.actual_work();', '  eprintln!("BATCH entry grant={:?} maximum_work={}", grant, maximum_work); let start=native.actual_work();')
    batch=batch.replace('if self.phase!=3||self.is_ready()||work==0{break}', 'if self.phase!=3||self.is_ready()||work==0{eprintln!("BATCH stop phase={} ready={} work={} index={} left={:?} demand={:?}",self.phase,self.is_ready(),work,index,left,demand); break}')
    batch=batch.replace('if !funds(left,demand){break}', 'if !funds(left,demand){eprintln!("BATCH stop unfunded index={} work={} left={:?} demand={:?}",index,work,left,demand);break}')
    batch=batch.replace('Ok(_)=>break,', 'Ok(other)=>{eprintln!("BATCH stop selection {:?} index={} work={} left={:?}",other,index,work,left);break},')
    batch=batch.replace('if progress==RetainedCloneProgress::default(){break}', 'if progress==RetainedCloneProgress::default(){eprintln!("BATCH stop zero index={} work={} left={:?}",index,work,left);break}')
    batch=batch.replace('  (RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(total),work:native.actual_work().saturating_sub(start)}),None)', '  eprintln!("BATCH exit total={:?} left={:?} native_work={}",total,left,native.actual_work().saturating_sub(start)); (RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(total),work:native.actual_work().saturating_sub(start)}),None)')
    codec_text=codec_text[:begin]+batch+codec_text[end:]
if os.getenv("SEMIO_BREP_CLOSE_TRACE"):
    codec_text = codec_text.replace(' pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{', '  pub fn probe_close_stage(&self)->&\'static str { if self.closed { "closed" } else if !self.closing { "start" } else if !self.output.terminal_is_empty() { "output" } else if self.binding.as_ref().is_some_and(|b| !b.terminal_is_empty()) { "binding" } else if !self.generic.terminal_is_empty() { "generic" } else if self.record.as_ref().is_some_and(|r| !r.terminal_is_empty()) { "record" } else if self.record.is_some() { "record-slot" } else { "finish" } }\n  pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{', 1)
(out / "native_snapshot.rs").write_text(codec_text)
registry = build / "semio-os-store-codec-registry/3175a64bb5eeb033/fingerprint/lib-semio_os_store_codec_registry.json"
identities.update({row[1]: row[3] for row in json.loads(registry.read_text())["deps"]})
receiver = out / "original.rs"
test_path = base / "🧬️schema/📸️snapshot/📥️original/🧪️tests/🦀️.rs"
test_copy = out / "source-test.rs"
test_copy.write_text(test_path.read_text().replace('include_str!("🔣️.json")', f'include_str!("{test_path.parent / "🔣️.json"}")').replace('use pack::snapshot::ArtifactPack;', 'use old_pack::snapshot::ArtifactPack;'))
test_path = test_copy
if os.getenv("SEMIO_BREP_PICKER_TETRAHEDRON"):
    fixture = root / "✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🎒️.pack.semio"
    fragment = f"""    let original = include_bytes!("{fixture}").to_vec();
    let expected = SemioBrepSnapshot::decode_pack(&original).unwrap();
    assert_eq!(expected.faces.len(), 4);
    assert_eq!(expected.encode_pack(), original);"""
    test_text = test_path.read_text()
    original_fixture = "    let expected = demo_brep_snapshot();\n    let original = expected.encode_pack();"
    assert test_text.count(original_fixture) == 1
    test_copy.write_text(test_text.replace(original_fixture, fragment).replace("use crate::schema::snapshot::demo_brep_snapshot;", "use crate::schema::snapshot::SemioBrepSnapshot;"))
if os.getenv("SEMIO_BREP_PICKER_CARRIER_SWEEP"):
    test_text = test_path.read_text()
    original_fixture = "    let expected = demo_brep_snapshot();\n    let original = expected.encode_pack();"
    fragment = """    let carrier = std::fs::read(std::env::var("SEMIO_BREP_PICKER_CARRIER").unwrap()).unwrap();
    assert_eq!(&carrier[..5], b"SBRP\\x01");
    let source_len = u16::from_le_bytes(carrier[7..9].try_into().unwrap()) as usize;
    let pack_len = u32::from_le_bytes(carrier[9..13].try_into().unwrap()) as usize;
    assert!(pack_len <= 4096);
    assert_eq!(carrier.len(), 13 + source_len + pack_len);
    let original = carrier[13 + source_len..].to_vec();
    let expected = SemioBrepSnapshot::decode_pack(&original).unwrap();
    assert!(!expected.faces.is_empty());"""
    assert test_text.count(original_fixture) == 1
    test_copy.write_text(test_text.replace(original_fixture, fragment).replace("use crate::schema::snapshot::demo_brep_snapshot;", "use crate::schema::snapshot::SemioBrepSnapshot;"))
if os.getenv("SEMIO_BREP_TOTAL_BUDGET"):
    test_text = test_path.read_text()
    items, bytes_ = map(int, os.environ["SEMIO_BREP_TOTAL_BUDGET"].split(":"))
    needle = "OperationId(921), Generation(1), offered, clock, u64::MAX, 1 << 24,"
    budget = f"RetainedCloneGrant {{ maximum_items: {items}, maximum_copy_bytes: {bytes_}, maximum_capacity_bytes: {bytes_}, maximum_release_bytes: {bytes_}, ..offered }}"
    assert test_text.count(needle) == 1
    test_text = test_text.replace(needle, needle.replace("offered", budget))
    test_text = test_text.replace('        assert!(receiver.is_ready());', '        eprintln!("decode cumulative {:?}", caller.cumulative_receipt());\n        assert!(receiver.is_ready());')
    test_text = test_text.replace("    caller.retire(offered);", '    eprintln!("fully retired cumulative {:?}", caller.cumulative_receipt());\n    caller.retire(offered);')
    test_copy.write_text(test_text)
if os.getenv("SEMIO_BREP_CUT_SWEEP"):
    test_copy = out / "source-test.rs"
    test_text = test_path.read_text()
    test_text = test_text.replace('let progress=semio_framework_job::testkit::with_native_decode_progress(Box::new(move |_|{', 'let cut=std::env::var("SEMIO_BREP_CUT_INDEX").unwrap().parse::<usize>().unwrap(); let mut seen=0usize; let progress=semio_framework_job::testkit::with_native_decode_progress(Box::new(move |_|{ seen+=1; if seen!=cut{return;}')
    test_text = test_text.replace('}).unwrap());\n            let after=caller.cumulative_receipt();', '}).unwrap_or_else(|error| panic!("cut receiving failed: {error:?}")));\n            let after=caller.cumulative_receipt();')
    test_text = test_text.replace('assert!((1..=maximum).contains(&progress.copied_items));', 'eprintln!("cut prefix {progress:?}; max {maximum}");')
    if os.getenv("SEMIO_BREP_NESTED_CUT"):
        test_text = test_text.replace('static TEST_CLOCK:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);', 'use crate::TEST_CLOCK;')
        test_text = test_text.replace('TEST_CLOCK.store(expired_at,std::sync::atomic::Ordering::SeqCst);', 'let _=expired_at;')
        test_text = test_text.replace('let after=caller.cumulative_receipt();', 'let after=caller.cumulative_receipt(); if TEST_CLOCK.load(std::sync::atomic::Ordering::SeqCst)==0 {continue;}')
    if os.getenv("SEMIO_BREP_RECORD_CUT"):
        test_text = test_text.replace('static TEST_CLOCK:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);', 'use crate::TEST_CLOCK;')
        test_text = test_text.replace('if expire&&!expired&&!receiver.receiver.assembling_record()', 'if expire&&!expired&&receiver.receiver.assembling_record()')
        test_text = test_text.replace('seen+=1; if seen!=cut{return;}', 'seen+=1; if !crate::NESTED_CUT.load(std::sync::atomic::Ordering::SeqCst)||seen<cut{return;} eprintln!("record checkpoint index {seen}");')
        test_text = test_text.replace('let after=caller.cumulative_receipt();', 'let after=caller.cumulative_receipt(); if TEST_CLOCK.load(std::sync::atomic::Ordering::SeqCst)==0 {continue;}')
        test_text = test_text.replace('panic!("cut receiving failed: {error:?}")', '{eprintln!("cut receiving failed: {error:?}"); error.effects}')
    test_copy.write_text(test_text)
    test_path = test_copy
if os.getenv("SEMIO_BREP_EXPLAIN_FAILURE"):
    test_copy = out / "source-test.rs"
    test_text = test_path.read_text().replace('include_str!("🔣️.json")', f'include_str!("{test_path.parent / "🔣️.json"}")')
    test_text = test_text.replace('unwrap_or_else(|_| panic!("native Pack decode failed at turn {step}"))', 'unwrap_or_else(|error| panic!("native Pack decode failed at turn {step}: {error:?}"))')
    if os.getenv("SEMIO_BREP_TEST_BYTES"):
        test_text = test_text.replace('maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,', f'maximum_copy_bytes: {int(os.environ["SEMIO_BREP_TEST_BYTES"])}, maximum_capacity_bytes: {int(os.environ["SEMIO_BREP_TEST_BYTES"])},')
        test_text = test_text.replace('maximum_release_bytes: 1 << 20,', f'maximum_release_bytes: {int(os.environ["SEMIO_BREP_TEST_BYTES"])},')
    if os.getenv("SEMIO_BREP_TEST_ITEMS"):
        test_text = test_text.replace('maximum_items: 4096, maximum_copy_bytes:', f'maximum_items: {int(os.environ["SEMIO_BREP_TEST_ITEMS"])}, maximum_copy_bytes:')
    test_text = test_text.replace('        let mut output = None;', '        let mut output = None;')
    test_text = test_text.replace('            }).unwrap_or_else(|error| panic!("native Pack decode failed at turn {step}: {error:?}"));', '            }).unwrap_or_else(|error| panic!("native Pack decode failed at turn {step}: {error:?}")); if [10,100,1000,10000,65535].contains(&step) { eprintln!("turn {step} receipt {:?} remaining {:?}", caller.cumulative_receipt(), caller.remaining_grant()); }')
    test_text = test_text.replace('        for _ in 0..turn_limit {\n            if receiver.terminal_is_empty() { break; }', '        eprintln!("before close case {:?} assembling={} slot_ready={} demand={:?} receipt={:?} remaining={:?} fuel={}", case, receiver.probe_assembling_record(), receiver.probe_record_ready(), receiver.close_demand(offered.maximum_copy_bytes), caller.cumulative_receipt(), caller.remaining_grant(), caller.fuel_remaining());\n        for close_turn in 0..turn_limit {\n            if receiver.terminal_is_empty() { break; }\n            if [10,100,1000,10000,65535].contains(&close_turn) { eprintln!("close turn {} receipt {:?} remaining {:?} fuel {} demand {:?}", close_turn, caller.cumulative_receipt(), caller.remaining_grant(), caller.fuel_remaining(), receiver.close_demand(offered.maximum_copy_bytes)); }')
    test_text = test_text.replace('        assert!(receiver.terminal_is_empty());', '        if !receiver.terminal_is_empty() { eprintln!("close failure case {:?}, demand {:?}, receipt {:?}, remaining {:?}", case, receiver.close_demand(offered.maximum_copy_bytes), caller.cumulative_receipt(), caller.remaining_grant()); caller.turn_with_decoder(offered, &mut decoder, |cx| { eprintln!("close axes {}", cx.retained_axes_text()); Ok(()) }).unwrap(); } assert!(receiver.terminal_is_empty());')
    test_text = test_text.replace('caller.retire(offered);', 'eprintln!("case {:?} final receipt {:?} remaining {:?}", case, caller.cumulative_receipt(), caller.remaining_grant()); caller.retire(offered);')
    test_text = test_text.replace('assert!(receiver.is_ready());', 'eprintln!("frontier assembling={} slot_ready={} receipt={:?} remaining={:?}", receiver.probe_assembling_record(), receiver.probe_record_ready(), caller.cumulative_receipt(), caller.remaining_grant()); caller.turn_with_decoder(offered, &mut decoder, |cx| { eprintln!("axes {}", cx.retained_axes_text()); Ok(()) }).unwrap(); assert!(receiver.is_ready());')
    original = original.replace("pub fn is_ready(&self) -> bool { self.pending.is_none() && self.receiver.is_ready() }", "pub fn is_ready(&self) -> bool { self.pending.is_none() && self.receiver.is_ready() }\n    pub fn probe_assembling_record(&self) -> bool { self.receiver.assembling_record() }\n    pub fn probe_record_ready(&self) -> bool { self.receiver.record_is_ready() }")
    if os.getenv("SEMIO_BREP_TURN_TRACE"):
        test_text = test_text.replace('cx.with_original_work_loan(maximum_turn_work, cx.deadline_us(), |cx| receiver.advance(&original, cx))', 'cx.with_original_work_loan(maximum_turn_work, cx.deadline_us(), |cx| { let result = receiver.advance(&original, cx); if step < 160 { eprintln!("semantic turn {step}: {result:?}"); } result })')
        original = original.replace('        let scoped_record = self.receiver.assembling_record()', '        if std::env::var_os("SEMIO_BREP_TURN_TRACE").is_some() { use std::sync::atomic::{AtomicUsize, Ordering}; static N: AtomicUsize = AtomicUsize::new(0); if N.fetch_add(1, Ordering::Relaxed) < 160 { eprintln!("quote action {:?} grant {:?} work {}", pending.action, pending.grant, pending.work); } }\n        let scoped_record = self.receiver.assembling_record()')
    if os.getenv("SEMIO_BREP_TURN_TRACE"):
        original = original.replace('        let pending = match self.pending.or(resident) {', '        { use std::sync::atomic::{AtomicUsize, Ordering}; static N: AtomicUsize = AtomicUsize::new(0); if N.fetch_add(1, Ordering::Relaxed) < 40 { eprintln!("resident resuming={} selected={} allowance={:?}", resuming, resident.is_some(), cx.native_receiving_resident_allowance()); } }\n        let pending = match self.pending.or(resident) {')
    if os.getenv("SEMIO_BREP_TURN_TRACE"):
        original = original.replace('        let pending = match self.pending.or(resident) {', '        { use std::sync::atomic::{AtomicBool, Ordering}; static SEEN: AtomicBool = AtomicBool::new(false); if !self.receiver.assembling_record() && !SEEN.swap(true, Ordering::Relaxed) { let held = cx.native_receiving_resident_allowance(); let body = held.as_ref().ok().and_then(|v| *v).map_or(0, |(g, _)| g.maximum_copy_bytes.min(grant.maximum_copy_bytes).min(65536)); eprintln!("first typed resuming={} selected={} allowance={:?} current={:?} body={} demand={:?} available={} selection={:?}", resuming, resident.is_some(), held, grant, body, self.receiver.demands(source, body), available, self.receiver.select_advance(source, body, available)); } }\n        let pending = match self.pending.or(resident) {')
    if os.getenv("SEMIO_BREP_CLOSE_TRACE"):
        original = original.replace('    pub fn close_demand(&self, body: usize)', '    pub fn probe_close_stage(&self)->&\'static str { if self.pending.is_some() { "pending" } else { self.receiver.probe_close_stage() } }\n    pub fn close_demand(&self, body: usize)')
        test_text = test_text.replace('            caller.turn_with_decoder(offered, &mut decoder, |cx| {\n                cx.with_original_retirement(|cx| receiver.close_step(cx).map(|_| ()))\n            }).unwrap();', '            let before = caller.cumulative_receipt(); let stage = receiver.probe_close_stage(); let mut inner = None;\n            caller.turn_with_decoder(offered, &mut decoder, |cx| {\n                cx.with_original_retirement(|cx| receiver.close_step(cx).map(|step| { inner = Some(step.progress()); }))\n            }).unwrap(); if close_turn < 30 || close_turn % 50 == 0 { eprintln!("CLOSE case={:?} turn={} stage={} inner={:?} before={:?} after={:?}", case["label"], close_turn, stage, inner, before, caller.cumulative_receipt()); }')
    if os.getenv("SEMIO_BREP_PHASE_SUMMARY"):
        test_text = test_text.replace('        for step in 0..cancel_after.unwrap_or(turn_limit) {', '        let mut generic_turns=0usize; let mut typed_turns=0usize;\n        for step in 0..cancel_after.unwrap_or(turn_limit) {\n            let assembling_before=receiver.probe_assembling_record(); if assembling_before { generic_turns+=1; } else { typed_turns+=1; }')
        test_text = test_text.replace('            }).unwrap_or_else(|error| panic!("native Pack decode failed at turn {step}: {error:?}"));', '            }).unwrap_or_else(|error| panic!("native Pack decode failed at turn {step}: {error:?}")); if assembling_before && !receiver.probe_assembling_record() { eprintln!("PHASE typed transition at turn {} receipt {:?}", step+1, caller.cumulative_receipt()); }')
        test_text = test_text.replace('        let mut output = None;', '        eprintln!("PHASE case {:?} generic_turns={} typed_turns={} receipt {:?}", case["label"],generic_turns,typed_turns,caller.cumulative_receipt());\n        let mut output = None;')
        test_text = test_text.replace('            if receiver.terminal_is_empty() { break; }\n            if [10,100,1000,10000,65535].contains(&close_turn)', '            if receiver.terminal_is_empty() { eprintln!("PHASE receiver close turns {} case {:?}",close_turn,case["label"]); break; }\n            if [10,100,1000,10000,65535].contains(&close_turn)')
    if os.getenv("SEMIO_BREP_CANCEL_ONLY"):
        test_text = test_text.replace('    for case in fixture["cases"].as_array().unwrap() {', '    for case in fixture["cases"].as_array().unwrap().iter().filter(|case| case["cancelAfter"].is_number()) {')
    if os.getenv("SEMIO_BREP_RETIREMENT_TURN"):
        test_text = test_text.replace('caller.turn_with_decoder(offered, &mut decoder, |cx| {\n                cx.with_original_retirement(|cx| receiver.close_step(cx).map(|_| ()))\n            }).unwrap();', 'caller.retirement_turn_with_decoder(offered, &mut decoder, |cx| receiver.close_step(cx).map(|_| ())).unwrap();')
        test_text = test_text.replace('caller.turn_with_decoder(offered, &mut decoder, |cx| cx.with_original_retirement(|cx| {\n                    let body', 'caller.retirement_turn_with_decoder(offered, &mut decoder, |cx| {\n                    let body').replace('                })).unwrap();\n            }\n            assert!(retirement.terminal_is_empty());', '                }).unwrap();\n            }\n            assert!(retirement.terminal_is_empty());')
    if os.getenv("SEMIO_BREP_ACTIVE_ACCOUNTING"):
        test_text = test_text.replace('        caller.turn_with_decoder(offered, &mut decoder, |cx| {\n            cx.with_original_work_loan(maximum_turn_work, cx.deadline_us(), |cx| receiver.advance(&original, cx))\n        }).unwrap_or_else(|error| panic!("native Pack decode failed at turn {step}: {error:?}"));', '        let before=caller.cumulative_receipt(); let generic=receiver.probe_assembling_record(); let mut inner=None;\n        caller.turn_with_decoder(offered, &mut decoder, |cx| {\n            cx.with_original_work_loan(maximum_turn_work, cx.deadline_us(), |cx| { let p=receiver.advance(&original, cx)?; inner=Some(p); Ok(p) })\n        }).unwrap_or_else(|error| panic!("native Pack decode failed at turn {step}: {error:?}")); eprintln!("ACTIVE case={} step={} generic={} inner={:?} before={:?} after={:?}", label,step,generic,inner,before,caller.cumulative_receipt());')
    test_copy.write_text(test_text)
    test_path = test_copy
original = original.replace('#[path = "🧪️tests/🦀️.rs"]', f'#[path = "{test_path}"]')
receiver.write_text(original)
pack = base / "🖼️assets/🧊️solid/🎒️.pack.semio"
main = out / "prepared-brep.rs"
demo_source = (base / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
demo = demo_source[demo_source.index("pub fn demo_brep_snapshot"):demo_source.index("//#endregion 🔖️Demo")]
main.write_text(r'''
extern crate semio_s_artifact_stdio_semio_brep_snapshot as snapshot_crate;
pub mod schema { pub mod snapshot { pub use snapshot_crate::schema::snapshot::*; use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3}; DEMO_SOURCE } }
#[path = "RECEIVER_PATH"] mod original;
#[path = "NATIVE_SNAPSHOT_PATH"] mod native_snapshot;
'''.replace("DEMO_SOURCE", demo).replace("RECEIVER_PATH", str(receiver)).replace("NATIVE_SNAPSHOT_PATH", str(out / "native_snapshot.rs")))
if os.getenv("SEMIO_BREP_NESTED_CUT") or os.getenv("SEMIO_BREP_RECORD_CUT"):
    main.write_text('static TEST_CLOCK:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);\nstatic NESTED_CUT:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);\n' + main.read_text())
command = ["rustc", "--edition=2021", "--test", "--crate-name", "prepared_brep", str(main), "-L", f"dependency={deps}", "-L", f"dependency={out}"]
for alias in ["semio_s_artifact_stdio_semio_base", "serde_json", "semio_framework_job", "semio_framework_job_context", "semio_framework_value", "semio_framework_value_native_owned", "semio_framework_dsl_record", "semio_os_kernel", "semio_s_plugin_block_hubs", "semio_framework_pack", "protocol", "semio_os_semio", "semio_framework_value_native_decoding_loan"]:
    target_alias = "pack" if alias == "semio_framework_pack" else alias
    fingerprint = by_alias[alias] if alias in by_alias else index[identities[target_alias]]
    if alias == "semio_framework_job":
        fingerprint = job
    artifact = rebuilt.get(fingerprint) or cached(fingerprint)
    command += ["--extern", f"{target_alias}={artifact}"]
    if fingerprint not in rebuilt and artifact.with_suffix(".rmeta").is_file():
        command += ["--extern", f"{target_alias}={artifact.with_suffix('.rmeta')}"]
artifact = cached(snapshot)
command += ["--extern", f"semio_s_artifact_stdio_semio_brep_snapshot={artifact}"]
if artifact.with_suffix(".rmeta").is_file(): command += ["--extern", f"semio_s_artifact_stdio_semio_brep_snapshot={artifact.with_suffix('.rmeta')}"]
old_pack = cached(build / "semio-framework-pack/ce856a6bb654c125/fingerprint/lib-pack.json")
command += ["--extern", f"old_pack={old_pack}"]
if old_pack.with_suffix(".rmeta").is_file(): command += ["--extern", f"old_pack={old_pack.with_suffix('.rmeta')}"]
compile_environment = {**os.environ, "RUSTC_BOOTSTRAP": "1"}
subprocess.run([*command, "-Zno-parallel-backend", "-Zthreads=1", "-Cdebuginfo=0", "-o", str(out / "prepared-brep")], env=compile_environment, check=True)
if os.getenv("SEMIO_BREP_CUT_SWEEP"):
    for cut in ((1,) if os.getenv("SEMIO_BREP_NESTED_CUT") or os.getenv("SEMIO_BREP_RECORD_CUT") else (1, 2, 4, 8, 16, 32, 64, 128)):
        print(f"checkpoint cut {cut}", flush=True)
        result = subprocess.run([str(out / "prepared-brep"), "original_brep_resumes_after_typed_deadline", "--nocapture"], env={**os.environ, "SEMIO_BREP_CUT_INDEX": str(cut)})
        print(f"checkpoint cut {cut}: exit {result.returncode}", flush=True)
elif os.getenv("SEMIO_BREP_PICKER_CARRIER_SWEEP"):
    for role in ("Window", "Cylinder", "Sphere"):
        carrier = ticket / "🗑️generated" / f"pinned-{role}.sbrep"
        print(f"paid native decode of {role} ({carrier.stat().st_size} bytes)", flush=True)
        subprocess.run(
            [str(out / "prepared-brep"), "original::tests::original_brep_keeps_its_source_through_admission_decode", "--exact", "--nocapture"],
            env={**os.environ, "SEMIO_BREP_PICKER_CARRIER": str(carrier)}, check=True,
        )
else:
    subprocess.run([str(out / "prepared-brep"), "--nocapture"], check=True)
