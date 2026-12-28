import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const file = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🦀️.rs";
const snapshotFile = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/🦀️.rs";
const manifestFile = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml";
const original = readFileSync(file, "utf8");
const addition = `
/// 🫴️ Receives the native BRep Pack through the original bounded record owner.
#[cfg(feature = "owned-receiving")]
impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for schema::snapshot::SemioBrepSnapshot {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: pack::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

#[cfg(all(test, feature = "owned-receiving"))]
mod original_pack_receiving_tests {
    use super::schema::snapshot::{SemioBrepSnapshot, demo_brep_snapshot};
    use pack::snapshot::ArtifactPack;
    use store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkPoll};

    #[test]
    fn bounded_original_pack_receives_and_retires_brep() {
        let expected = demo_brep_snapshot();
        let source = expected.encode_pack();
        assert!(source.len() <= 65_536);
        let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 16 << 20, maximum_capacity_bytes: 16 << 20, maximum_release_bytes: 16 << 20, maximum_depth: 128 };
        let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
        let mut observer = |_| true;
        let mut native = semio_framework_value::NativeDecodeControl::new(16 << 20, &mut observer);
        let mut limits = pack::PackLimits::default(); limits.max_file_len = 65_536; limits.max_segment_len = 65_536; limits.max_total_alloc = 16 << 20; limits.max_items = 4096; limits.max_symbols = 4096;
        assert!(SemioBrepSnapshot::admit_original_pack(&source, limits.clone(), &native, denied).unwrap().is_none());
        let (mut owner, _) = SemioBrepSnapshot::admit_original_pack(&source, limits, &native, grant).unwrap().unwrap();
        let mut wallet = AuthoringWallet::new(grant, 1 << 30);
        for _ in 0..100_000 {
            if owner.is_ready() { break; }
            let paid = wallet.run_invoked(grant, 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 4096, effect)).unwrap().unwrap().output;
            if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
        }
        assert!(owner.is_ready());
        let mut output = None; owner.take_into(&mut output, grant).unwrap();
        assert_eq!(output.as_ref().unwrap(), &expected);
        for _ in 0..100_000 {
            if owner.terminal_is_empty() { break; }
            let paid = wallet.run_invoked(grant, 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
            if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
        }
        assert!(owner.terminal_is_empty());
        let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
        for _ in 0..100_000 {
            if retirement.terminal_is_empty() { break; }
            let (turn, _) = wallet.run_settled(grant, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap(); turn.result.unwrap();
        }
        assert!(retirement.terminal_is_empty());
    }

    #[test]
    fn cancelling_original_pack_closes_without_output() {
        let source = demo_brep_snapshot().encode_pack();
        let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 16 << 20, maximum_capacity_bytes: 16 << 20, maximum_release_bytes: 16 << 20, maximum_depth: 128 };
        let mut observer = |_| true;
        let mut native = semio_framework_value::NativeDecodeControl::new(16 << 20, &mut observer);
        let mut limits = pack::PackLimits::default(); limits.max_file_len = 65_536; limits.max_segment_len = 65_536; limits.max_total_alloc = 16 << 20; limits.max_items = 4096; limits.max_symbols = 4096;
        let (mut owner, _) = SemioBrepSnapshot::admit_original_pack(&source, limits, &native, grant).unwrap().unwrap();
        let mut wallet = AuthoringWallet::new(grant, 1 << 30);
        let paid = wallet.run_invoked(grant, 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 1, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
        assert!(!owner.is_ready());
        for _ in 0..100_000 {
            if owner.terminal_is_empty() { break; }
            let paid = wallet.run_invoked(grant, 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
            if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
        }
        assert!(owner.terminal_is_empty());
    }
}
`;
const output = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "brep-receiver.patch");
mkdirSync(dirname(output), { recursive: true });
const snapshot = readFileSync(snapshotFile, "utf8");
let count = 0;
const nextSnapshot = snapshot.replace(/^#\[derive\([^\n]*(?:DslRecord|DslEnum)\)\]$/gm, line => { count++; return `${line}\n#[cfg_attr(feature = "owned-receiving", derive(semio_framework_dsl_record_derive::DslOwnedReceiving))]`; });
if (count !== 14) throw new Error(`expected 14 BRep owned receiving types, got ${count}`);
const manifest = readFileSync(manifestFile, "utf8");
if (manifest.split("testkit = []").length !== 2) throw new Error("snapshot feature anchor changed");
const nextManifest = manifest.replace("testkit = []", 'testkit = []\nowned-receiving = ["semio-s-artifact-stdio-semio-base/geometry-owned-receiving"]');
writeFileSync(output, createPatch(file, original, original + addition, "live", "proposed") + createPatch(snapshotFile, snapshot, nextSnapshot, "live", "proposed") + createPatch(manifestFile, manifest, nextManifest, "live", "proposed"));
console.log(`staged ${output}`);
