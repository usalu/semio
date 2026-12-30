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
source = (root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/📥️picker-pages/🦀️.rs").read_text()
start = source.index("fn brep_fragment_size(")
end = source.index("\n#[cfg(test)]", start)
fragment = source[start:end].replace("super::SOURCE_CARRIER_HEADER_BYTES", "semio_s_plugin_block_hubs::brep::SOURCE_CARRIER_HEADER_BYTES").replace("super::INLINE_CARRIER_MAX_BYTES", "semio_s_plugin_block_hubs::brep::INLINE_CARRIER_MAX_BYTES")
test = (editor / "📂️brep-import/🧪️tests/🦀️.rs").read_text()
body = test[test.index("    let law:"):test.index("        let mut receiver =")]
body = body.replace('include_str!("🔣️.json")', f'include_str!("{editor / "📂️brep-import/🧪️tests/🔣️.json"}")')
pack = root / '✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🎒️.pack.semio'
body = body.replace('include_bytes!("../../../../../../../../../🧪️tests/🧫️fixtures/🧊️brep-solid/🎒️.pack.semio")', f'include_bytes!("{pack}")')
body = body.replace('for case in law["cases"].as_array().unwrap() {', 'for _ in 0..1 {')
if os.environ.get("BREP_STOCK"):
    body = body.replace('OperationId(operation), Generation(1), total,', 'OperationId(operation), Generation(1), RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 8 << 20, maximum_capacity_bytes: 8 << 20, maximum_release_bytes: 8 << 20, ..grant },')
prelude = '''use pack::snapshot::ArtifactPack;
use semio_framework::kernel::{CommandPageCursor, FixedCommandPage, COMMAND_PAGE_MAXIMUM_BYTES};
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::original_media::{Control, Phase, RawPicker, ResultCode, Transport, ORIGINAL_MEDIA_COMMAND_KIND, OriginalMediaLoan};
use semio_s_plugin_block_hubs::brep::{encode_source_carrier, Frame, Unit, SemioBrepSnapshot, SourceCarrierPreparation, PreparedSourceCarrier};
use semio_framework_job::{StepContext, OriginalTurnFailure};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
'''
ending = '''        let mut receiver = BrepPickerPages::default();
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
    media = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/🦀️.rs").read_text()
    effect = media[media.index("pub fn with_picker_original_effect("):].replace("pub fn with_picker_original_effect(", "fn effect(", 1)
    if os.environ.get("BREP_PAGES_ONLY"):
        close_from = test.index("        for _ in 0..maximum_turns {\n            if picker.terminal_is_empty()")
        actual_close = test[close_from:]
        transferred_close = r"""
        receiver.begin_close();
        let mut returned = std::mem::ManuallyDrop::new(output.take());
        let mut release = semio_framework_value::retained_clone::RetainedCloneClose::default();
        for _ in 0..maximum_turns {
            if receiver.terminal_is_empty() && returned.is_none() && release.is_empty() { break; }
            caller.turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| {
                if !receiver.terminal_is_empty() { return receiver.close_step(cx).map(|_| ()); }
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = release.next_owner_demands::<Vec<u8>>(returned.is_some(), &None, body)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                    use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
                    if !release.is_empty() { return release.step_granted(body, effect); }
                    let turn = release.begin_granted(&mut returned, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome {
                        result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                        work: turn.work,
                    })
                }).map(|_| ())
            })).unwrap();
        }
        assert!(receiver.terminal_is_empty() && returned.is_none() && release.is_empty());
        println!("moved BRep page reader preserved and retired all {} bytes", carrier.len());
"""
        pages = ending[:ending.index("        let mut preparation")] + transferred_close + actual_close
        path.write_text(prelude + "\n" + fragment + "\nfn main() {\n" + body + pages)
        binary = out / "reader"
        subprocess.run(["rustc", "--edition=2021", "-L", f"dependency={deps}", *flags, str(path), "-o", str(binary)], check=True)
        subprocess.run([str(binary)], check=True)
        raise SystemExit(0)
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
    if os.environ.get("BREP_PREVIEW_ONLY"):
        hub = root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep"
        if os.environ.get("BREP_PREVIEW_LIVE_HUB"):
            live = (hub / "🦀️.rs").read_text()
            import re
            live = re.sub(r'#\[path = "([^"]+)"\]', lambda match: '#[path = "' + str(hub / match[1]) + '"]', live)
            root_live = out / "hub-live.rs"
            root_live.write_text(live)
            cached_hub = next(Path(flags[i + 1].split("=", 1)[1]) for i in range(len(flags)-1) if flags[i] == "--extern" and flags[i + 1].startswith("semio_s_plugin_block_hubs="))
            fingerprint = cached_hub.parent.parent / "fingerprint/lib-semio_s_plugin_block_hubs.json"
            identities = {entry[1]: entry[3] for entry in json.loads(fingerprint.read_text())["deps"]}
            index = {}
            for file in build.glob("*/*/fingerprint/lib-*"):
                if not file.suffix:
                    data = file.read_text()
                    if len(data) == 16:
                        index[int.from_bytes(bytes.fromhex(data), "little")] = file
            live_flags = []
            for alias, identity in identities.items():
                stamp = index[identity]
                artifact = stamp.parent.parent / "out" / f"lib{stamp.name[4:].replace('-', '_')}-{stamp.parent.parent.name}.rlib"
                assert artifact.is_file(), artifact
                live_flags += ["--extern", f"{alias}={artifact}", "--extern", f"{alias}={artifact.with_suffix('.rmeta')}"]
            live_root = out / "src.rs"
            live_root.write_text(f'extern crate pack; pub use pack as reexported_pack; #[path = "{root_live}"] pub mod brep;\n'.replace("extern crate pack; pub use pack as reexported_pack;", "pub extern crate pack;"))
            live_hub = out / "liblive_hub.rlib"
            subprocess.run(["rustc", "--edition=2021", "--crate-name", "live_hub", "--crate-type=rlib", "-L", f"dependency={deps}", *live_flags, str(live_root), "-o", str(live_hub)], check=True)
            flags = [arg for i, arg in enumerate(flags) if not arg.startswith("semio_s_plugin_block_hubs=") and not (arg == "--extern" and flags[i + 1].startswith("semio_s_plugin_block_hubs="))]
            flags += ["--extern", f"semio_s_plugin_block_hubs={live_hub}"]
        owner = (hub / "🖼️picker-preview/🦀️.rs").read_text()
        owner = owner.replace("with_picker_original_effect};", "};\nuse crate::with_picker_original_effect;")
        if os.environ.get("BREP_PREVIEW_GEOMETRY"):
            owner = owner.replace("impl BrepPickerPreview {", """impl BrepPickerPreview {
    pub fn fixture_geometry(&mut self, input: SemioBrepSnapshot) { *self.decoded = Some(input); }
    pub fn fixture_release_geometry(&mut self) -> SemioBrepSnapshot { self.decoded.take().unwrap() }
    pub fn fixture_prepare<T, const N: usize>(&mut self, input: &mut OriginalGuestMediaInput<T, N>, loan: OriginalMediaLoan<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.prepared.is_some() { return Ok(true); }
        self.step_source(input, loan, cx)
    }
""")
        owner_file = out / "preview.rs"
        owner_file.write_text(owner)
        effect = media[media.index("pub fn with_picker_original_effect("):]
        setup = """
use semio_s_plugin_block_hubs::brep::InlineBrepPreview;
use inline::InlineBrepReceiving;
use preview::BrepPickerPreview;
"""
        if os.environ.get("BREP_PREVIEW_TETRAHEDRON"):
            fixture_source = (hub / "🧪️tests/🦀️.rs").read_text()
            fixture_begin = fixture_source.index("fn planar_solid_fixture(")
            fixture_end = fixture_source.index("\n#[test]", fixture_begin)
            fixture = root / "✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json"
            setup += 'use std::collections::HashMap;\nuse semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;\nuse semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCurve, BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepSurface, BrepVertex};\n'
            setup += fixture_source[fixture_begin:fixture_end].replace('include_str!("../../../🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json")', f'include_str!("{fixture}")')
            body = body.replace(f'let pack = include_bytes!("{pack}");\n    let expected = SemioBrepSnapshot::decode_pack(pack).unwrap();', 'let (_, expected) = planar_solid_fixture("vertices");\n    let authored_pack = expected.encode_pack();\n    let pack = authored_pack.as_slice();')
            assert "let authored_pack" in body
            assert os.environ.get("BREP_PREVIEW_LIVE_HUB")
            for alias in ("semio_s_artifact_stdio_semio_base", "semio_s_artifact_stdio_semio_brep_schema"):
                flags.extend(value for i, value in enumerate(live_flags) if value.startswith(alias + "=") or (value == "--extern" and live_flags[i + 1].startswith(alias + "=")))
        selected_carrier = os.environ.get("BREP_PREVIEW_CARRIER")
        if selected_carrier:
            assert os.environ.get("BREP_PREVIEW_GEOMETRY") and os.environ.get("BREP_PREVIEW_LIVE_HUB")
            begin = body.index("    let pack =")
            end = body.index("    let maximum_turns", begin)
            body = body[:begin] + """    let carrier = std::fs::read(std::env::var("BREP_PREVIEW_CARRIER").unwrap()).unwrap();
    assert_eq!(&carrier[..7], b"SBRP\\x01\\x01\\x02");
    let id_len = u16::from_le_bytes(carrier[7..9].try_into().unwrap()) as usize;
    let pack_len = u32::from_le_bytes(carrier[9..13].try_into().unwrap()) as usize;
    assert_eq!(carrier.len(), 13 + id_len + pack_len);
    let id = std::str::from_utf8(&carrier[13..13+id_len]).unwrap();
    let pack = &carrier[13+id_len..];
    let expected = SemioBrepSnapshot::decode_pack(pack).unwrap();
""" + body[end:]
        close_from = test.index("        for _ in 0..maximum_turns {\n            if picker.terminal_is_empty()")
        actual_close = test[close_from:]
        probe = r"""
        let mut preview = BrepPickerPreview::default();
        for _ in 0..maximum_turns {
            if caller.turn_with_decoder(grant, &mut decoder, |cx| preview.step(picker.format_input().unwrap(), loan, cx)).unwrap() { break; }
        }
        let (original, solid) = preview.source().expect("decoded shared picker source");
        assert_eq!(original.pack(), pack);
        assert_eq!(solid, &expected);
        assert_eq!(preview.label(), Some(id));
        let glb = preview.glb_mut().as_ref().expect("drawable shared BRep preview");
        assert_eq!(&glb[..4], b"glTF");
        let length = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let metadata:serde_json::Value = serde_json::from_slice(&glb[20..20+length]).unwrap();
        let view = metadata["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize;
        let start = 28+length+metadata["bufferViews"][view]["byteOffset"].as_u64().unwrap_or_default() as usize;
        assert_eq!(&glb[start..start+carrier.len()], carrier);
        preview.begin_close();
        for _ in 0..maximum_turns {
            if preview.terminal_is_empty() { break; }
            caller.turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| preview.close_step(cx).map(|_| ()))).unwrap();
        }
        assert!(preview.terminal_is_empty());
        println!("shared BRep prepared and retired an exact {}-byte carrier with a drawable GLB", carrier.len());
"""
        modules = f'\n#[path = "{owner_file}"] mod preview; #[path = "{original_copy}"] mod original; #[path = "{inline_path}"] mod inline;\n'
        if os.environ.get("BREP_PREVIEW_GEOMETRY"):
            modules = f'\n#[path = "{owner_file}"] mod preview;\n'
            setup = setup.replace("use inline::InlineBrepReceiving;", "use semio_s_plugin_block_hubs::brep::InlineBrepReceiving;")
            probe = probe.replace("        for _ in 0..maximum_turns {", """        for _ in 0..maximum_turns {
            if caller.turn_with_decoder(grant, &mut decoder, |cx| preview.fixture_prepare(picker.format_input().unwrap(), loan, cx)).unwrap() { break; }
        }
        eprintln!("fixture topology {:?}, authored {:?}", (expected.vertices.len(), expected.edges.len(), expected.coedges.len(), expected.faces.len(), expected.loops.len(), expected.shells.len(), expected.solids.len()), expected.faces.iter().map(|face| (&face.id, &face.surface)).collect::<Vec<_>>());
        preview.fixture_geometry(expected.clone());
        for _ in 0..maximum_turns {""", 1)
            probe = probe.replace("        preview.begin_close();", "        assert_eq!(preview.fixture_release_geometry(), expected);\n        preview.begin_close();")
            probe = probe.replace("shared BRep prepared and retired", "shared BRep picker preparation and fixture-seeded geometry produced and retired")
        if os.environ.get("BREP_PREVIEW_TETRAHEDRON"):
            probe = probe.replace("        assert_eq!(preview.fixture_release_geometry(), expected);\n", "")
            probe = probe.replace("        preview.begin_close();", '        let filename = std::env::var("BREP_PREVIEW_OUTPUT").unwrap();\n        std::fs::write(&filename, pack).unwrap();\n        std::fs::write(format!("{filename}.glb"), glb).unwrap();\n        std::fs::write(format!("{filename}.sbrep"), &carrier).unwrap();\n        assert_eq!(preview.fixture_release_geometry(), expected);\n        preview.begin_close();')
        if selected_carrier:
            probe = probe.replace("        assert_eq!(preview.fixture_release_geometry(), expected);", '        std::fs::write(std::env::var("BREP_PREVIEW_OUTPUT").unwrap(), &*glb).unwrap();\n        assert_eq!(preview.fixture_release_geometry(), expected);')
        path.write_text(prelude + modules + setup + fragment + effect + "\nfn main() {\n" + body + probe + actual_close)
        binary = out / "preview"
        subprocess.run(["rustc", "--edition=2021", "-L", f"dependency={deps}", *flags, str(path), "-o", str(binary)], check=True)
        subprocess.run([str(binary)], check=True)
        raise SystemExit(0)
    path.write_text(prelude + f'\n#[path = "{original_copy}"] mod original; #[path = "{inline_path}"] mod inline; use inline::InlineBrepReceiving;\n' + fragment + "\n" + effect + "\nfn main() {\n" + body + ending)
    binary = out / "reader"
    subprocess.run(["rustc", "--edition=2021", "-L", f"dependency={deps}", *flags, str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
