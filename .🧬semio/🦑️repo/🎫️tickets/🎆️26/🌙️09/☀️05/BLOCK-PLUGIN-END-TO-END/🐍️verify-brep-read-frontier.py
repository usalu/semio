"""🧪 Exercise the actual Block BRep page reader through the original picker."""
import os
import json
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).parent
root = Path.cwd()
build = Path(os.environ["SEMIO_PORTABLE_RUST_BUILD"])
editor = root / "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
source = (editor / "🧰️retained-commands/🦀️.rs").read_text()
fragment = source[source.index("fn brep_fragment_size("):source.index("/// \\u{1f4dd}", source.index("pub(super) struct Block3dBrepPageReceiver"))] if "/// \\u{1f4dd}" in source[source.index("pub(super) struct Block3dBrepPageReceiver"):] else ""
if not fragment:
    start = source.index("fn brep_fragment_size(")
    end = source.index("\n}\n", source.index("pub fn terminal_is_empty", start)) + 2
    fragment = source[start:end]
fragment = fragment.replace("pub(super)", "pub(crate)")
test = (editor / "📂️brep-import/🧪️tests/🦀️.rs").read_text()
body = test[test.index("    let law:"):test.index("        let mut receiver =")]
body = body.replace('include_str!("🔣️.json")', f'include_str!("{editor / "📂️brep-import/🧪️tests/🔣️.json"}")')
pack = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio"
body = body.replace('include_bytes!("../../../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio")', f'include_bytes!("{pack}")')
body = body.replace('for case in law["cases"].as_array().unwrap() {', 'for _ in 0..1 {')
if os.environ.get("BREP_STOCK"):
    body = body.replace('OperationId(operation), Generation(1), grant,', 'OperationId(operation), Generation(1), RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 8 << 20, maximum_capacity_bytes: 8 << 20, maximum_release_bytes: 8 << 20, ..grant },')
prelude = '''use pack::snapshot::ArtifactPack;
use semio_framework::kernel::{CommandPageCursor, FixedCommandPage, COMMAND_PAGE_MAXIMUM_BYTES};
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::original_media::{Control, Phase, RawPicker, ResultCode, Transport, ORIGINAL_MEDIA_COMMAND_KIND, OriginalMediaLoan};
use semio_s_plugin_block_hubs::brep::{encode_source_carrier, Frame, Unit, SemioBrepSnapshot, SourceCarrierPreparation, PreparedSourceCarrier};
use semio_framework_job::{StepContext, OriginalTurnFailure};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
'''
ending = '''        let mut receiver = Block3dBrepPageReceiver::default();
        let mut output = None;
        for turn in 0..maximum_turns {
            let ready = caller.turn_with_decoder(grant, &mut decoder, |cx| {
                let input = picker.format_input().unwrap();
                if receiver.step(input, loan, cx)? { receiver.take(input, loan, &mut output, cx)?; }
                Ok(output.is_some())
            }).unwrap();
            if ready { println!("complete at {turn} turns"); break; }
        }
        assert_eq!(output.as_deref(), Some(carrier.as_slice()), "received {} of {} bytes", receiver.received(), carrier.len());
        let mut preparation: Option<SourceCarrierPreparation> = None;
        let mut prepared: Option<PreparedSourceCarrier> = None;
        let mut decoded = None;
        let mut receiving = InlineBrepReceiving::default();
        for turn in 0..maximum_turns {
            let ready = caller.turn_with_decoder(grant, &mut decoder, |cx| {
                if picker.format_input().unwrap().current_input(loan, cx)?.is_none() { return Ok(false); }
                if let Some(carrier) = prepared.as_ref() {
                    if receiving.step(carrier, cx)? { return receiving.take(carrier, &mut decoded, cx); }
                    return Ok(false);
                }
                let generation = cx.generation().0;
                if let Some(owner) = preparation.as_mut() {
                    effect(cx, |effect| {
                        if owner.ready() {
                            let (value, progress) = owner.take(generation, effect)?;
                            prepared = value;
                            Ok(progress)
                        } else { owner.step(generation, effect) }
                    })?;
                } else {
                    effect(cx, |effect| {
                        let (owner, progress) = SourceCarrierPreparation::start(&mut output, generation, effect)?;
                        preparation = owner;
                        Ok(progress)
                    })?;
                }
                Ok(false)
            }).unwrap();
            if ready { println!("decoded at {turn} turns; equal {}; receipt {:?}", decoded.as_ref() == Some(&expected), caller.cumulative_receipt()); std::process::exit(0); }
        }
        eprintln!("stalled: output {}, preparation {}, prepared {}, decoded {}, remaining {:?}, receipt {:?}", output.is_some(), preparation.is_some(), prepared.is_some(), decoded.is_some(), caller.remaining_grant(), caller.cumulative_receipt());
        eprintln!("remaining fuel {}", caller.lend_context().fuel_remaining());
        std::process::exit(1);
    }
}
'''
if os.environ.get("BREP_BATCH"):
    ending = ending.replace('if receiving.step(carrier, cx)? { return receiving.take(carrier, &mut decoded, cx); }\n                    return Ok(false);', 'for _ in 0..64 { if cx.should_yield() { break; } if receiving.step(carrier, cx)? { return receiving.take(carrier, &mut decoded, cx); } }\n                    return Ok(false);')
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temporary:
    out = Path(temporary)
    deps = out / "deps"
    deps.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            target = deps / artifact.name
            if not target.exists(): target.symlink_to(artifact)
    flags = []
    editor_fingerprint = build / "semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
    identities = {entry[1]: entry[3] for entry in json.loads(editor_fingerprint.read_text())["deps"]}
    snapshot_fingerprint = build / "semio-s-artifact-stdio-semio-brep-snapshot/7acc4655eefb1c58/fingerprint/lib-semio_s_artifact_stdio_semio_brep_snapshot.json"
    identities.update({entry[1]: entry[3] for entry in json.loads(snapshot_fingerprint.read_text())["deps"]})
    for name, alias in [("semio-framework", "semio_framework"), ("semio-framework-job", "semio_framework_job"), ("semio-framework-value", "semio_framework_value"), ("semio-plugin", "semio_plugin"), ("semio-s-plugin-block-hubs", "semio_s_plugin_block_hubs"), ("semio-framework-pack", "pack"), ("serde_json", "serde_json"), ("semio-framework-dsl-record", "semio_framework_dsl_record"), ("semio-framework-value-native-owned", "semio_framework_value_native_owned"), ("semio-os-kernel", "semio_os_kernel")]:
        choices = [p for p in (build / name).glob(f"*/*/lib{alias}-*.rlib") if p.with_suffix(".rmeta").is_file()]
        def matches(path):
            stamps = list((path.parent.parent / "fingerprint").glob("lib-*"))
            return any(p.suffix == "" and len(p.read_text()) == 16 and int.from_bytes(bytes.fromhex(p.read_text()), "little") == identities[alias] for p in stamps)
        library = next(p for p in choices if matches(p))
        flags.extend(["--extern", f"{alias}={library}", "--extern", f"{alias}={library.with_suffix('.rmeta')}"])
    path = out / "reader.rs"
    actual = (editor / "📂️brep-import/🦀️.rs").read_text()
    effect = actual[actual.index("fn original_effect("):actual.index("\n#[cfg(test)]")].replace("fn original_effect(", "fn effect(", 1)
    inline = (root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🛬️inline-receiving/🦀️.rs").read_text()
    inline = inline.replace("use super::{INLINE_SOURCE_MAX_DECODED_BYTES, OriginalBrepReceiving, PreparedSourceCarrier, SemioBrepSnapshot};", "use semio_s_plugin_block_hubs::brep::{INLINE_SOURCE_MAX_DECODED_BYTES, PreparedSourceCarrier, SemioBrepSnapshot}; use crate::original::OriginalBrepReceiving;")
    inline = inline.replace("crate::pack::PackLimits", "pack::PackLimits")
    inline = inline.replace('cx.set_stage("brep-decode-admission");', 'cx.set_stage("brep-decode-admission"); if TRACE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3 { eprintln!("admission attempt"); }')
    inline = inline.replace('self.admission.close_step(cx)?;', 'if TRACE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 12 { eprintln!("closing demand {:?} interrupted {} settling {} failed {} fuel {} grant {:?} yields {}", self.admission.close_demand(), self.admission.frame_interrupted(), self.admission.settling(), self.admission.is_failed(), cx.fuel_remaining(), cx.retained_grant(), cx.retirement_should_yield()); } self.admission.close_step(cx)?;', 1)
    inline = inline.replace('receiver.advance(carrier.pack(), cx)?;', 'if TRACE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 12 { eprintln!("decode advance ready {} fuel {} grant {:?}", receiver.is_ready(), cx.fuel_remaining(), cx.retained_grant()); } receiver.advance(carrier.pack(), cx)?;')
    inline = inline.replace("use semio_framework_job::", "static TRACE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);\nuse semio_framework_job::", 1)
    inline_path = out / "inline.rs"
    inline_path.write_text(inline)
    original_path = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/📥️original/🦀️.rs"
    original = original_path.read_text().replace("use crate::schema::snapshot::SemioBrepSnapshot;", "use semio_s_plugin_block_hubs::brep::SemioBrepSnapshot;\nuse semio_os_kernel as store;")
    original = original.replace('let available = cx.fuel_remaining().saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);', 'let available = cx.fuel_remaining().saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK)' + (' / 2' if os.environ.get("BREP_HALF") else '') + ';')
    if os.environ.get("BREP_LOCAL_BATCH"):
        original = original.replace('let (work, items) = match action { OwnedAdvanceSelection::Local { work } => (work, 1),', 'let (overhead_items, overhead_copy, overhead_work) = semio_framework_job::original_receiving_scope_headroom();\n                let (work, items) = match action { OwnedAdvanceSelection::Local { work } => (work.max(available.saturating_sub(overhead_work).min(4096)), 256.min(grant.maximum_items.saturating_sub(overhead_items))),')
        original = original.replace('maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes,', 'maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(overhead_copy).min(65536), maximum_capacity_bytes: grant.maximum_capacity_bytes.min(65536), maximum_release_bytes: grant.maximum_release_bytes.min(65536),')
        original = original.replace('self.receiver.step_local_poll(source, native, pending.body, effect)', 'self.receiver.step_local_batch(source, native, pending.body, effect).0')
    original = original.replace('if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, pending.demand)', 'if TRACE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3 { eprintln!("selection work {} available {} demand {:?} pending {:?} offered {:?}", pending.work, available, pending.demand, pending.grant, grant); }\n        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, pending.demand)')
    original = original.replace('|| available < pending.work\n        {\n            return Ok(Default::default());', '|| available < pending.work\n        {\n            if ZERO.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3 { eprintln!("grant denied: demand {:?} pending {:?} available {} offered {:?} axes {}", pending.demand, pending.grant, available, grant, cx.retained_axes_text()); }\n            return Ok(Default::default());')
    original = original.replace('if !completed { return Ok(Default::default()); }', 'if !completed { if ZERO.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3 { eprintln!("scope not entered: available {available} pending work {} grant {:?} offered {:?}", pending.work, pending.grant, grant); } return Ok(Default::default()); }')
    original = original.replace('let progress = scope.retained_output().map_or_else(Default::default, |poll| poll.retained_progress());', 'let progress = scope.retained_output().map_or_else(Default::default, |poll| poll.retained_progress());\n        if TRACE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 8 { eprintln!("scope progress {:?}, pending {}, refused {}", progress, scope.retained_output().is_some_and(|p| p.is_pending()), scope.is_refused()); }', 1)
    original = original.replace("use semio_framework_dsl_record::", "static TRACE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0); static ZERO: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);\nuse semio_framework_dsl_record::", 1)
    original_copy = out / "original.rs"
    original_copy.write_text(original)
    path.write_text(prelude + f'\n#[path = "{original_copy}"] mod original; #[path = "{inline_path}"] mod inline; use inline::InlineBrepReceiving;\n' + fragment + "\n" + effect + "\nfn main() {\n" + body + ending)
    binary = out / "reader"
    subprocess.run(["rustc", "--edition=2021", "-L", f"dependency={deps}", *flags, str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
