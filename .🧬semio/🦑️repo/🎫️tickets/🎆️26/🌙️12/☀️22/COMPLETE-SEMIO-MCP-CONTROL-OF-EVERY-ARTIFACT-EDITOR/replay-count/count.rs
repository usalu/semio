//! ⏱️ Measurement: the replay initializer alone over the real cut note pairs, every unit filed under the stage it ran in.

use crate::NoteSnapshot;
use crate::op::NoteMutation;
use crate::editor::note::NotePlayApp;
use semio_framework_job::StepContext;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::ValueError;
use semio_framework_value::RetirementDemand;
use store::os_store::document_store_owners::{DocumentStoreOwnerProducer, DocumentStoreOwners, DocumentStoreOwnersAdmissionError};

type App = semio_plugin::EditorApp<NotePlayApp>;

struct Owners;

impl DocumentStoreOwnerProducer<NoteSnapshot, NoteMutation> for Owners {
    fn source_demands() -> Result<RetirementDemand, ValueError> {
        <App as semio_plugin::ArtifactApp>::document_store_owners_source_demands()
    }
    fn admit_sources(grant: RetainedCloneGrant) -> Result<(DocumentStoreOwners<NoteSnapshot, NoteMutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<NoteSnapshot, NoteMutation>> {
        <App as semio_plugin::ArtifactApp>::persisted_document_store_owners(grant).expect("the note names its document owners")
    }
}

#[derive(Default, Clone, Copy)]
struct Row {
    units: u64,
    idle: u64,
    items: u64,
    bytes: u64,
    capacity: u64,
    released: u64,
    nanos: u128,
}

/// 🗂️ The kind of work a stage is.
fn group(stage: &str) -> &'static str {
    if stage.starts_with("settle") { "retire-displaced" }
    else if stage.starts_with("fold.finish") { "close-temporaries" }
    else if stage.starts_with("fold.projection") || stage.starts_with("fold.history") || stage.starts_with("fold.issuer") { "projection" }
    else if stage.ends_with("+allocate") || stage.ends_with("+copy") { "apply-copy" }
    else if stage.ends_with("+release") { "apply-retire" }
    else if stage.starts_with("fold.producer") { "apply" }
    else if stage.ends_with("digest") { "digest" }
    else if stage.starts_with("commit") { "record" }
    else if stage.starts_with("SeedHistory") || stage.starts_with("ValidateEdit") { "seed" }
    else { "other" }
}

#[semio_framework_async_macros::async_test]
async fn replay_units_by_stage() {
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 18, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };
    for (edits, pack, spr) in [(1usize, include_bytes!("pairs/note-1.pack").as_slice(), include_bytes!("pairs/note-1.spr").as_slice()), (7, include_bytes!("pairs/note-7.pack").as_slice(), include_bytes!("pairs/note-7.spr").as_slice()), (32, include_bytes!("pairs/note-32.pack").as_slice(), include_bytes!("pairs/note-32.spr").as_slice())] {
        let envelope = store::os_store::text_format::parse_document_pack::<NoteSnapshot, NoteMutation>(pack, spr, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("the cut pair parses").into_envelope();
        let (operation, generation) = (semio_framework_job::OperationId(5), semio_framework_job::Generation(1));
        let schema = <App as semio_plugin::ArtifactApp>::DOCUMENT_SCHEMA;
        let mut init = store::os_store::ArtifactStoreReplayInitializer::<NoteSnapshot, NoteMutation, Owners>::new(envelope, schema, operation, generation, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()));
        let stock = RetainedCloneGrant { maximum_items: 1 << 26, maximum_copy_bytes: 1 << 31, maximum_capacity_bytes: 1 << 31, maximum_release_bytes: 1 << 31, maximum_depth: 4096 };
        let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation, generation, stock, || Some(1), u64::MAX, 1 << 26);
        let mut decoder = semio_framework_job::OriginalJobDecodeOwner::empty();
        let mut rows = std::collections::BTreeMap::<String, Row>::new();
        let mut matrix = std::collections::BTreeMap::<(u64, &str), u64>::new();
        let (mut units, mut ended) = (0u64, None);
        while ended.is_none() {
            let stage = init.unit_stage();
            if matches!(stage.as_str(), "Complete" | "Fault" | "Cancelled") {
                ended = Some(stage);
                break;
            }
            let phase = format!("{:?}", init.phase);
            let position = ["position: ", "index: ", "edit: "].iter().find_map(|key| phase.split_once(key).and_then(|(_, rest)| rest.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u64>().ok()));
            let began = std::time::Instant::now();
            let turn = caller.turn_with_decoder(grant, &mut decoder, |cx: &mut StepContext<'_>| store::os_store::ArtifactStoreInitializationAuthority::step(&mut init, cx).map(|_| ()));
            let row = rows.entry(stage.clone()).or_default();
            row.nanos += began.elapsed().as_nanos();
            let spent = caller.receipt();
            let stage = if stage.starts_with("fold.producer.step") { stage.clone() + if spent.released_bytes > 0 { "+release" } else if spent.retained_capacity_bytes > 0 { "+allocate" } else if spent.copied_bytes > 0 { "+copy" } else { "+nothing" } } else { stage };
            if let Some(at) = position {
                *matrix.entry((at + 1, group(&stage))).or_default() += 1;
            }
            row.units += 1;
            row.idle += u64::from(spent == RetainedCloneProgress::default());
            row.items += spent.copied_items as u64;
            row.bytes += spent.copied_bytes as u64;
            row.capacity += spent.retained_capacity_bytes as u64;
            row.released += spent.released_bytes as u64;
            if let Err(failure) = turn {
                ended = Some(format!("failed at {stage}: {}", failure.primary.message()));
            }
            units += 1;
            if units > 3_000_000 {
                ended = Some(format!("stuck at {stage}"));
            }
        }
        let names = ["retire-displaced", "close-temporaries", "projection", "apply", "apply-copy", "apply-retire", "digest", "record", "seed", "other"];
        println!("[replay-count] edits={edits} | edit | {}", names.join(" | "));
        for k in 1..=edits as u64 {
            println!("[replay-count] edits={edits} | {k} | {}", names.map(|name| matrix.get(&(k, name)).copied().unwrap_or(0).to_string()).join(" | "));
        }
        println!("[replay-count] edits={edits} replay_turns={units} end={}", ended.unwrap_or_default());
        let mut sorted = rows.into_iter().collect::<Vec<_>>();
        sorted.sort_by_key(|(_, row)| std::cmp::Reverse(row.units));
        println!("[replay-count] edits={edits} | stage | replay turns | idle | items | copied B | capacity B | released B | us");
        for (stage, row) in sorted {
            println!("[replay-count] edits={edits} | {stage} | {} | {} | {} | {} | {} | {} | {}", row.units, row.idle, row.items, row.bytes, row.capacity, row.released, row.nanos / 1000);
        }
        std::mem::forget(init);
        std::mem::forget(caller);
        std::mem::forget(decoder);
    }
}
