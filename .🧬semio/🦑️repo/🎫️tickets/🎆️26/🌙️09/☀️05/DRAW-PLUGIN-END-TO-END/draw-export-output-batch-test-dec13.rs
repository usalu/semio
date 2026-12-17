//! 🧪 Exercise Draw output turns with the real original caller and queue.
#[path = "EFFECT_PATH"]
mod effect;

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::{RetireOwned, retirement::controlled::ControlledRetirement};
use semio_plugin_decl_media::ArtifactOutputChunks;

#[derive(RetireOwned)]
struct OwnedSerializerOutput { pages: Vec<Vec<u8>>, contiguous: Vec<u8> }
#[derive(RetireOwned)]
struct DownloadOwners { raw: Option<OwnedSerializerOutput>, chunks: Option<ArtifactOutputChunks>, pending_page: Option<Vec<u8>> }
struct Work { download: ControlledRetirement<DownloadOwners>, phase: &'static str, page: usize, cursor: usize }

const OUTPUT_LIMIT: usize = ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES;
const PAGE_INPUT: usize = ArtifactOutputChunks::CHUNK_BYTES / 4 * 3;
const STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1 << 20, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20,
    maximum_release_bytes: 64 << 20, maximum_depth: 64,
};
const TURN: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 64, maximum_copy_bytes: 1 << 19, maximum_capacity_bytes: 1 << 19,
    maximum_release_bytes: 1 << 19, maximum_depth: 64,
};
BATCH_CONSTANT

impl Work {
    fn new(raw: Vec<u8>, pages: Vec<Vec<u8>>) -> Self {
        let data = DownloadOwners { raw: Some(OwnedSerializerOutput { contiguous: raw, pages }), chunks: None, pending_page: None };
        Self { download: ControlledRetirement::new(data).unwrap_or_else(|_| panic!("output fixture admission")), phase: "output", page: 0, cursor: 0 }
    }
OUTPUT_METHODS
}

fn caller() -> OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(7311), Generation(1), STOCK, || Some(0), u64::MAX, 1 << 26)
}

fn retire<T: RetireOwned>(owner: &mut ControlledRetirement<T>) {
    for _ in 0..1_000_000 {
        if owner.terminal_is_empty() { return; }
        let d = owner.next_demand(1 << 20).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes.max(1 << 20),
            maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        effect::with_effect(grant, 1 << 30, &mut None, |value| { let _ = owner.step(1 << 20, value); });
    }
    panic!("retirement stalled");
}

fn advance(work: &mut Work, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    #[cfg(batched)]
    { work.advance_output_batch(cx) }
    #[cfg(not(batched))]
    { work.advance_output(cx) }
}

#[test]
fn export_transport_reconstructs_large_output() {
    use std::io::Write;
    let raw = match std::env::var_os("EXPORT_TEST_RAW") {
        Some(path) => std::fs::read(path).unwrap(),
        None => (0..FIXTURE_BYTES).map(|i| ((i * MULTIPLIER + i / STEP_DIVISOR) & 255) as u8).collect(),
    };
    let expected_chunks = raw.len().div_ceil(PAGE_INPUT);
    let mut work = Work::new(raw, Vec::new());
    let mut fixture = caller();
    let (mut crossings, mut items, mut fuel, mut most_items) = (0, 0, 0, 0);
    while work.phase == "output" {
        let grant = if std::env::var_os("EXPORT_TEST_EXACT").is_some() {
            exact_grant(work.output_demands().unwrap())
        } else {
            TURN
        };
        fixture.turn(grant, |cx| {
            let at = cx.retained_progress();
            let available = cx.fuel_remaining();
            advance(&mut work, cx)?;
            let units = cx.retained_progress().copied_items - at.copied_items;
            let spent = available - cx.fuel_remaining();
            assert!(units > 0 && spent > 0, "funded turn made no progress");
            items += units;
            fuel += spent;
            most_items = most_items.max(units);
            Ok(())
        }).unwrap();
        crossings += 1;
        assert!(crossings < 8000);
    }
    assert_eq!(work.phase, "publish");
    let exact = std::env::var_os("EXPORT_TEST_EXACT").is_some();
    assert_eq!(most_items, if cfg!(batched) && !exact { 16 } else { 1 });
    let queue = work.download.original().unwrap().chunks.as_ref().unwrap();
    assert!(queue.is_sealed());
    let mut output = std::fs::File::create(std::env::var("EXPORT_TEST_ENCODED").unwrap()).unwrap();
    let chunks = queue.chunks_remaining();
    assert_eq!(chunks, expected_chunks);
    while let Some(chunk) = queue.take_chunk().unwrap() { output.write_all(&chunk).unwrap(); }
    drop(output);
    retire(&mut work.download);
    fixture.retire_exact();
    println!("transport crossings={crossings} units={items} work={fuel} max_batch={most_items} chunks={chunks}");
}

fn exact_grant(demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: demand.copy_bytes,
        maximum_capacity_bytes: demand.capacity_bytes,
        maximum_release_bytes: demand.release_bytes,
        maximum_depth: demand.depth,
    }
}

#[cfg(batched)]
#[test]
fn export_batch_preserves_progress_on_late_failure() {
    let mut work = Work::new(Vec::new(), vec![b"ABC".to_vec(), vec![0; PAGE_INPUT + 1]]);
    let mut fixture = caller();
    let result = fixture.turn(TURN, |cx| {
        let start = cx.retained_progress();
        let reserved = cx.reserved_return_progress();
        let failure = work.advance_output_batch(cx).unwrap_err();
        let progress = cx.fresh_retained_progress_since(start, reserved).unwrap();
        assert_eq!(failure.effects, progress);
        assert!(progress.copied_items >= 3);
        Err::<(), OriginalTurnFailure>(failure)
    });
    let _ = result.unwrap_err();
    let owners = work.download.original().unwrap();
    assert_eq!(owners.chunks.as_ref().unwrap().chunks_remaining(), 1);
    assert!(owners.pending_page.is_none());
    retire(&mut work.download);
    fixture.retire_exact();
}

#[cfg(batched)]
#[test]
fn export_batch_yields_without_mutation_on_unfunded_entry() {
    let mut work = Work::new(b"ABC".to_vec(), Vec::new());
    let mut fixture = caller();
    fixture.turn(RetainedCloneGrant::default(), |cx| {
        let start = cx.retained_progress();
        let fuel = cx.fuel_remaining();
        work.advance_output_batch(cx)?;
        assert_eq!(cx.retained_progress(), start);
        assert_eq!(cx.fuel_remaining(), fuel);
        Ok(())
    }).unwrap();
    assert!(work.download.original().unwrap().chunks.is_none());
    retire(&mut work.download);
    fixture.retire_exact();
}

#[cfg(batched)]
#[test]
fn export_batch_preserves_single_step_and_deadline() {
    let mut work = Work::new(b"ABC".to_vec(), Vec::new());
    let mut fixture = caller();
    fixture.turn(TURN, |cx| {
        let start = cx.retained_progress();
        let fuel = cx.fuel_remaining();
        cx.with_original_work_loan_for_step(64, 0, 0, |cx| {
            assert!(cx.should_yield());
            work.advance_output_batch(cx)
        })?;
        assert_eq!(cx.retained_progress(), start);
        assert_eq!(cx.fuel_remaining(), fuel);
        cx.with_original_work_loan_for_step(64, u64::MAX, 0, |cx| {
            assert_eq!(cx.semantic_step_limit(), Some(1));
            work.advance_output_batch(cx)
        })?;
        assert_eq!(cx.retained_progress().copied_items - start.copied_items, 1);
        assert_eq!(fuel - cx.fuel_remaining(), 1);
        Ok(())
    }).unwrap();
    let owners = work.download.original().unwrap();
    assert!(owners.chunks.is_some());
    assert!(owners.pending_page.is_none());
    assert_eq!(work.cursor, 0);
    retire(&mut work.download);
    fixture.retire_exact();
}

#[cfg(batched)]
#[test]
fn export_batch_preserves_owned_partial_output_on_cancellation() {
    let mut work = Work::new(Vec::new(), vec![b"ABC".to_vec(); 20]);
    let mut fixture = caller();
    fixture.turn(TURN, |cx| work.advance_output_batch(cx)).unwrap();
    let page = work.page;
    let before = work.download.original().unwrap().chunks.as_ref().unwrap().chunks_remaining();
    assert!(page > 0 && before > 0);
    fixture.cancel().cancel_now();
    {
        let mut cx = fixture.lend_context();
        let progress = cx.retained_progress();
        let fuel = cx.fuel_remaining();
        assert!(cx.is_cancelled());
        work.advance_output_batch(&mut cx).unwrap();
        assert_eq!(cx.retained_progress(), progress);
        assert_eq!(cx.fuel_remaining(), fuel);
    }
    let owners = work.download.original().unwrap();
    assert_eq!(owners.chunks.as_ref().unwrap().chunks_remaining(), before);
    assert_eq!(work.page, page);
    retire(&mut work.download);
    fixture.retire_exact();
}
