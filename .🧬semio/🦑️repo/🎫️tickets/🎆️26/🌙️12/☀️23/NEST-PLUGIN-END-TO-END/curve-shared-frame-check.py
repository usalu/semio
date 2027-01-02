from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

engine = next(Path("✏️s").glob("*plugins/*nest/*engine"))
base = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
foundation = next(engine.glob("*foundation/*.rs"))
linear = next(engine.glob("*linear/🦀️.rs"))
inference = next(base.glob("*schema/*inferences/*linear/*.rs"))
snapshot = next(base.glob("*schema/*snapshot/*.rs"))
job = next(base.glob("*editor/*modes/*edit/*tools/*nest/*job/*.rs"))
tool = job.parent.parent / "🦀️.rs"
publication = json.loads(next(tool.parent.glob("*tests/*fixtures/linear-publication.json")).read_text())
case = json.loads((inference.parent / "🧪️tests/linear-progress.json").read_text())
with sqlite3.connect(":memory:") as db:
    assert db.execute("select 1.0 / 2.0").fetchone()[0] == 0.5
    assert db.execute("select min(8, 3), 3 + min(2, 20000 - 3)").fetchone() == (3, 5)
    placed, = db.execute("select min(?, cast(? / ? as integer))", (case["quantity"], case["editedLength"], case["elementLength"])).fetchone()
    assert placed == case["placedAfterEdit"]
    assert case["quantity"] - placed == case["unplacedAfterEdit"]
    publication_count, = db.execute("""
        with recursive schedule(completed, count) as (
            select ?, 1
            union all
            select completed + min(max(completed, ?), 1024), count + 1
            from schedule where completed + min(max(completed, ?), 1024) < ?
        ) select max(count) + 1 from schedule
    """, (case["quantum"], case["quantum"], case["quantum"], case["quantity"])).fetchone()
    assert publication_count < case["maxPublications"]
    checks = []
    for row in case["acceptance"]:
        flags = [row.get(key, False) for key in ("announce", "restate", "chunks", "outbox")]
        expected, = db.execute("select ? or ? or ? or ? or ? is null or ? != ?", (*flags, row["completed"], row["completed"], row["total"])).fetchone()
        assert bool(expected) is row["pending"]
        progress = "None" if row["completed"] is None else f'Some(({row["completed"]}, {row["total"]}))'
        checks.append(f'assert_eq!(linear_accept_pending({", ".join(str(flag).lower() for flag in flags)}, {progress}), {str(row["pending"]).lower()});')
    chunks = []
    for row in publication["cases"]:
        expected, = db.execute("""
            with recursive candidates(n) as (
                select min(?, 32) union all select n / 2 from candidates where n > 0
            ) select coalesce(max(n), 0) from candidates where n > 0 and ? + n * ? <= ?
        """, (row["rows"], publication["header"], row["rowBytes"], publication["limit"])).fetchone()
        assert expected == row["first"]
        chunks.append(f'assert_eq!(bounded_operation_chunk(&vec![(); {row["rows"]}], |rows| Ok::<_, ()>(((), vec![0; {publication["header"]} + rows.len() * {row["rowBytes"]}]))).map_or(0, |(count, _, _)| count), {expected});')
    offsets = []
    for row in publication["offsets"]:
        a, b = row["current"]
        x, y = row["expected"]
        c, d = row["offset"]
        e, f = row["length"]
        valid, = db.execute("select ? = ? and ? = ? and (? != 0 or ? != 0) and ? + ? <= ? and ? + ? <= ?", (a, c, b, d, e, f, a, e, x, b, f, y)).fetchone()
        expected = [a + e, b + f] if valid else None
        assert expected == row["next"]
        output = "None" if expected is None else f'Some(({expected[0]}, {expected[1]}))'
        offsets.append(f'assert_eq!(linear_next_offsets(({a}, {b}), ({x}, {y}), ({c}, {d}), ({e}, {f})), {output});')
    db.execute("create table mixed (copy integer, length integer)")
    db.executemany("insert into mixed values (?, ?)", enumerate(publication["mixed"]["lengths"]))
    assert [row[0] for row in db.execute("select copy from mixed where length <= 6 order by copy")] == publication["mixed"]["placed"]
    assert [row[0] for row in db.execute("select copy from mixed where length > 6 order by copy")] == publication["mixed"]["unplaced"]
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="linear-", dir=generated) as directory:
    work = Path(directory)
    lib = work / "libsemio_s_plugin_nest_foundation.rlib"
    subprocess.run([str(rust), "--edition=2021", "--crate-type=rlib", "--crate-name", "semio_s_plugin_nest_foundation", str(foundation), "-o", str(lib)], check=True)
    source = inference.read_text().split("#[cfg(test)]")[0]
    start = source.index("    /// 📏️ Quotes the fixed move")
    end = source.index("    fn staged_row(", start)
    source = source[:start] + source[end:]
    source = source.replace("use semio_framework_value_derive::{FromValue, ToValue};", "")
    source = source.replace(", ToValue, FromValue, semio_framework_value::RetireOwned", "")
    source = "\n".join(line for line in source.splitlines() if not line.startswith("#[value("))
    source = source.replace("//! 📏️ Stock-independent linear document, events and checkpointed solve service.", "")
    snapshot_source = snapshot.read_text()
    start = snapshot_source.index("pub fn linear_result_matches")
    end = snapshot_source.index("\n}\n", start) + 2
    result_guard = snapshot_source[start:end]
    schedule = re.search(r"fn next_linear_preview\(completed: usize\) -> usize \{[^}]+\}", job.read_text()).group()
    acceptance = re.search(r"fn linear_accept_pending\([^}]+\}", job.read_text()).group()
    source_job = job.read_text()
    def item(text, marker):
        start = text.index(marker)
        opening = text.index("{", start)
        depth = 1
        end = opening + 1
        while depth:
            depth += (text[end] == "{") - (text[end] == "}")
            end += 1
        return text[start:end]
    credit_step = item(source_job, "fn advance_linear_solve")
    scene_source = (base / "🖼️scene/🦀️.rs").read_text()
    frame_api = "#[derive(Clone, Debug)]\n" + item(scene_source, "pub enum LinearPreview") + "\n" + item(scene_source, "impl std::ops::Deref for LinearPreview") + "\n" + item(scene_source, "pub fn linear_preview")
    result_guard += "\n" + item(snapshot_source, "pub fn linear_result_parts_match")
    result_guard += "\n" + item(snapshot_source, "pub fn linear_batch_matches")
    start = source_job.index("fn bounded_operation_chunk")
    end = source_job.index("\n}\n", start) + 2
    bounded_chunk = source_job[start:end]
    start = source_job.index("fn linear_next_offsets")
    end = source_job.index("\n}\n", start) + 2
    offset_guard = source_job[start:end]
    batches = next(base.glob("*schema/*mutations/*linear-result/*publication-batch/*.rs")).read_text(encoding="utf-8")
    limit = re.search(r"^const MAXIMUM_ROWS:[^;]+;", batches, re.M).group()
    borrowed = limit + "\n" + item(batches, "struct LinearResultBatch") + "\n" + item(batches, "impl<'a> LinearResultBatch")
    emission = borrowed + "\n" + item(source_job, "struct LinearEmission") + "\n" + item(source_job, "impl LinearEmission")
    run_id = item(source_job, "fn linear_run_id")
    revalidate = item(source_job, "fn linear_publication_conflicts")
    layout_ops = item(source_job, "pub fn layout_ops")
    refuse_layout = item(source_job, "fn refuse_large_layout")
    visibility = item((tool.parent / "🏃️run-core.rs").read_text(), "fn run_view_allowed(")
    harness = work / "check.rs"
    harness.write_text('''
extern crate self as semio_s_plugin_nest_engine;
pub mod foundation { pub use semio_s_plugin_nest_foundation::*; }
#[path = "ENGINE"] pub mod linear;
pub mod schema { pub mod snapshot {
    pub type Nest2dPoint = [f64; 2];
    #[derive(Clone, Debug, PartialEq)] pub struct Nest2dInstanceKey { pub part_id: String, pub copy: u32 }
    #[derive(Clone, Debug, PartialEq)] pub struct Nest2dLinearElement { pub part_id: String, pub copy: u32, pub start: Nest2dPoint, pub end: Nest2dPoint, pub pinned_distance: Option<f64> }
    #[derive(Clone, Copy, Debug, PartialEq)] pub enum Nest2dLinearPriority { Input, LongestFirst, ShortestFirst }
    #[derive(Clone, Debug, PartialEq)] pub struct Nest2dLinearSnapshot { pub curve: Vec<Nest2dPoint>, pub elements: Vec<Nest2dLinearElement>, pub gap: f64, pub priority: Nest2dLinearPriority }
    pub static PLACEMENT_CLONES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    #[derive(Debug, PartialEq)] pub struct Nest2dLinearPlacement { pub instance: Nest2dInstanceKey, pub distance: f64, pub translation: Nest2dPoint, pub angle: f64 }
    impl Clone for Nest2dLinearPlacement { fn clone(&self) -> Self { PLACEMENT_CLONES.fetch_add(1, std::sync::atomic::Ordering::Relaxed); Self { instance: self.instance.clone(), distance: self.distance, translation: self.translation, angle: self.angle } } }
    #[derive(Clone, Debug, Default, PartialEq)] pub struct Nest2dLinearResult { pub placements: Vec<Nest2dLinearPlacement>, pub unplaced: Vec<Nest2dInstanceKey> }
    #[derive(Clone)] pub struct Nest2dRules { pub linear: Option<Nest2dLinearSnapshot> }
    #[derive(Clone)] pub struct Nest2dStoredLinearResult { pub run_id: String, pub source: String, pub result: Nest2dLinearResult }
    #[derive(Clone)] pub struct Nest2dSnapshot { pub rules: Nest2dRules, pub linear_result: Option<Nest2dStoredLinearResult>, pub linear_stage: Option<()> }
    pub fn linear_source_identity(plan: &Nest2dLinearSnapshot) -> String { format!("{}:{}", plan.elements.len(), plan.gap) }
    RESULT_GUARD
}}
mod inference { SOURCE }
mod inferences { pub mod linear { pub use crate::schema::snapshot::Nest2dLinearResult; pub use crate::inference::idle_preview; } }
use inference::LinearSolve;
CREDIT_STEP
FRAME_API
const QUANTA_PER_TICK: u32 = QUANTUM;
const LINEAR_PREVIEW_INTERVAL_MAX: usize = 1024;
SCHEDULE
ACCEPTANCE
const OPERATION_BYTES_MAX: usize = 4096;
BOUNDED_CHUNK
OFFSET_GUARD
#[derive(Clone, Debug)] struct BeginLinearResult { run_id: String, source: String, placements: u32, unplaced: u32 }
#[derive(Clone, Debug)] struct AppendLinearResult { run_id: String, source: String, placement_offset: u32, unplaced_offset: u32, placements: Vec<Nest2dLinearPlacement>, unplaced: Vec<Nest2dInstanceKey> }
#[derive(Clone, Debug)] struct SealLinearResult { run_id: String, source: String }
#[derive(Clone, Debug)] struct Nest2dPlacement { part_id: String }
#[derive(Clone, Debug)] struct SetPlacements { placements: Vec<Nest2dPlacement> }
#[derive(Clone, Debug)] struct MovePlacements { placements: Vec<Nest2dPlacement> }
mod protocol { #[derive(Debug)] pub enum ProtocolError { LimitExceeded(&'static str) } }
#[derive(Clone, Debug)] enum Nest2dMutation { BeginLinearResult(BeginLinearResult), AppendLinearResult(AppendLinearResult), SealLinearResult(SealLinearResult), SetPlacements(SetPlacements), MovePlacements(MovePlacements) }
#[derive(Clone, Copy)] struct ToolRunId { app_instance_id: u32, run: u64 }
#[derive(Clone, Copy)] struct ToolRunIdentity { id: ToolRunId, generation: u32, base_revision: [u8; 32] }
RUN_ID
const REASON_LAYOUT_TOO_LARGE: u16 = 0;
enum ToolRunStepKind { Danger }
enum JobPublicationKind { Fault }
struct Outbox;
impl Outbox { fn new(_: JobPublicationKind, _: Vec<u8>) -> Box<Self> { Box::new(Self) } }
struct Writer { reason: Option<u16>, retracted: bool }
impl Writer { fn step(&mut self, _: ToolRunStepKind, _: u16, reason: u16, _: Option<()>, _: &[()]) -> Result<(), ()> { self.reason = Some(reason); Ok(()) } fn progress(&mut self, _: ()) {} }
struct Session;
struct Metrics { phase: u8 }
impl Session { fn metrics(&self) -> Metrics { Metrics { phase: 0 } } }
fn phase_stage(_: u8) -> u16 { 0 }
struct Nest2dRunView;
struct Nest2dNestRunJob { writer: Writer, session: Session, outbox: Option<Box<Outbox>>, pending_fault: Option<&'static [u8]>, chunks: Vec<()>, owed: bool, replacing: bool, restating: bool, lent: bool }
impl Nest2dNestRunJob { fn progress(&self, _: &Nest2dRunView) {} fn lend(&mut self, _: Option<()>) { self.lent = true; } REFUSE_LAYOUT }
thread_local! { static ENCODED: std::cell::RefCell<std::collections::BTreeMap<Vec<u8>, Nest2dMutation>> = Default::default(); }
impl Nest2dMutation { fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { let bytes = format!("{:?}", self).into_bytes(); ENCODED.with(|items| items.borrow_mut().insert(bytes.clone(), self.clone())); Ok(bytes) } }
EMISSION
REVALIDATE
LAYOUT_OPS
#[derive(Clone, Copy, PartialEq)] enum ToolRunState { Running, Finalized }
VISIBILITY
use schema::snapshot::*;
fn main() {
    let identity = ToolRunIdentity { id: ToolRunId { app_instance_id: 1, run: 1 }, generation: 0, base_revision: [1; 32] };
    let other = ToolRunIdentity { base_revision: [2; 32], ..identity };
    assert_ne!(linear_run_id(identity, 1), linear_run_id(identity, 2));
    assert_ne!(linear_run_id(identity, 1), linear_run_id(other, 1));
    let mut refusal = Nest2dNestRunJob { writer: Writer { reason: None, retracted: true }, session: Session, outbox: None, pending_fault: None, chunks: vec![()], owed: true, replacing: true, restating: false, lent: false };
    refusal.refuse_large_layout(&Nest2dRunView);
    assert!(refusal.writer.retracted && refusal.writer.reason == Some(REASON_LAYOUT_TOO_LARGE) && refusal.lent && refusal.restating && refusal.pending_fault.is_some());
    assert!(refusal.chunks.is_empty() && !refusal.owed && !refusal.replacing);
    let rows = vec![Nest2dPlacement { part_id: "ok".into() }, Nest2dPlacement { part_id: "x".repeat(OVERSIZED_PLANAR_ID) }];
    assert!(matches!(layout_ops(&rows), Err(protocol::ProtocolError::LimitExceeded("nest2d-layout-operation-bytes"))));
    let rows = vec![Nest2dPlacement { part_id: "a".repeat(100) }; 100];
    let operations = layout_ops(&rows).unwrap();
    assert!(operations.len() > 1 && operations.iter().all(|bytes| bytes.len() <= OPERATION_BYTES_MAX));
    CHECKS
    CHUNK_CHECKS
    OFFSET_CHECKS
    assert!(run_view_allowed(ToolRunState::Running, true, Some([1; 32]), None));
    assert!(run_view_allowed(ToolRunState::Running, true, Some([1; 32]), Some([1; 32])));
    assert!(!run_view_allowed(ToolRunState::Running, true, Some([1; 32]), Some([2; 32])));
    assert!(!run_view_allowed(ToolRunState::Running, false, None, Some([2; 32])));
    assert!(run_view_allowed(ToolRunState::Running, false, Some([2; 32]), Some([2; 32])));
    assert!(run_view_allowed(ToolRunState::Finalized, true, Some([1; 32]), Some([1; 32])));
    assert!(!run_view_allowed(ToolRunState::Finalized, true, Some([1; 32]), Some([2; 32])));
    assert!(!run_view_allowed(ToolRunState::Finalized, false, None, Some([1; 32])));
    let mut next = 0;
    let mut publications = 0;
    for completed in (QUANTUM as usize..=QUANTITY).step_by(QUANTUM as usize) {
        if completed >= next || completed == QUANTITY { publications += 1; next = next_linear_preview(completed); }
    }
    assert_eq!(publications, PUBLICATIONS);
    let input = Nest2dLinearSnapshot { curve: vec![[0.0, 0.0], [10.0, 0.0]], elements: (0..20_000).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None }).collect(), gap: 0.0, priority: Nest2dLinearPriority::Input };
    let tiny = Nest2dLinearSnapshot { curve: vec![[0.,0.],[10.,0.]], elements: vec![Nest2dLinearElement { part_id:"beam".into(), copy:0, start:[0.,0.],end:[1.,0.],pinned_distance:None }],gap:0., priority: Nest2dLinearPriority::Input };
    let doc=Nest2dSnapshot { rules:Nest2dRules { linear:Some(tiny.clone()) },linear_result:None,linear_stage:None };
    let first=linear_preview(&doc,None).unwrap(); let second=linear_preview(&doc,None).unwrap();
    let (LinearPreview::Shared(first),LinearPreview::Shared(second))=(first,second) else { panic!("expected shared preview") };
    assert!(std::sync::Arc::ptr_eq(&first,&second)); assert_eq!(first.placements[0].distance,0.5);
    let live=inference::solve(&tiny,&mut || false).unwrap().unwrap();
    assert!(matches!(linear_preview(&doc,Some(&live)), Some(LinearPreview::Borrowed(frame)) if std::ptr::eq(frame,&live)));
    let mut changed=doc.clone(); changed.rules.linear.as_mut().unwrap().gap=0.25;
    let LinearPreview::Shared(fresh)=linear_preview(&changed,None).unwrap() else { panic!("expected new frame") };
    assert!(!std::sync::Arc::ptr_eq(&first,&fresh));
    let mut saved=doc.clone(); saved.linear_result=Some(Nest2dStoredLinearResult { run_id:"saved".into(),source:linear_source_identity(&tiny),result:live.clone() });
    assert!(matches!(linear_preview(&saved,None),Some(LinearPreview::Borrowed(frame)) if std::ptr::eq(frame,&saved.linear_result.as_ref().unwrap().result)));
    let mut bounded = inference::LinearSolve::new(&input).unwrap();
    assert_eq!(advance_linear_solve(&mut bounded, 8, &mut || true), (0, 20_000));
    let mut spent = 0;
    assert_eq!(advance_linear_solve(&mut bounded, 8, &mut || { if spent == 3 { true } else { spent += 1; false } }), (3, 20_000));
    assert_eq!(advance_linear_solve(&mut bounded, 2, &mut || false), (5, 20_000));
    let mut job = inference::LinearSolve::new(&input).unwrap();
    assert!(!job.advance(8));
    assert_eq!(job.progress(), (8, 20_000));
    assert_eq!(job.result().placements[0].distance, 0.5);
    job.cancel();
    assert!(!job.advance(100));
    assert_eq!(job.progress(), (8, 20_000));
    let mut edited = input.clone(); edited.curve[1][0] = 4.0;
    let mut job = inference::LinearSolve::new(&edited).unwrap();
    while !job.advance(8) {}
    assert_eq!(job.result().placements.len(), 4);
    assert_eq!(job.result().unplaced.len(), 19_996);
    let mut small = input.clone(); small.elements.truncate(100);
    let result = inference::solve(&small, &mut || false).unwrap().unwrap();
    let head = Nest2dSnapshot { rules: Nest2dRules { linear: Some(small.clone()) }, linear_result: None, linear_stage: None };
    let mut emission = LinearEmission { run_id: "run".into(), source: linear_source_identity(&small), placement: 0, unplaced: 0, began: false, sealed: false };
    let mut operations = Vec::new();
    while let Some((operation, bytes)) = emission.next(&small, &result).unwrap() {
        assert!(bytes.len() <= OPERATION_BYTES_MAX);
        operations.push({ assert_eq!(operation.encode_op().unwrap(), bytes); operation });
    }
    assert!(!linear_publication_conflicts(&head, &operations));
    assert!(linear_publication_conflicts(&head, &operations[..operations.len() - 1]));
    let mut installed = head.clone(); installed.linear_result = Some(Nest2dStoredLinearResult { run_id: "run".into(), source: String::new(), result: Nest2dLinearResult::default() });
    assert!(linear_publication_conflicts(&installed, &operations));
    let mut staged = head.clone(); staged.linear_stage = Some(());
    assert!(linear_publication_conflicts(&staged, &operations));
    let mut stale = head.clone(); stale.rules.linear.as_mut().unwrap().gap = 0.5;
    assert!(linear_publication_conflicts(&stale, &operations));
    let mut malformed = operations.clone();
    for operation in &mut malformed { if let Nest2dMutation::AppendLinearResult(append) = operation { if let Some(row) = append.placements.first_mut() { row.distance += 0.25; break; } } }
    assert!(linear_publication_conflicts(&head, &malformed));
    let repeated = operations[1].clone(); operations.insert(2, repeated);
    assert!(linear_publication_conflicts(&head, &operations));
    let mut oversized = result.clone(); oversized.placements[0].instance.part_id = "x".repeat(OPERATION_BYTES_MAX);
    let mut oversized_plan = small.clone(); oversized_plan.elements[0].part_id = oversized.placements[0].instance.part_id.clone();
    let mut emission = LinearEmission { run_id: "second".into(), source: linear_source_identity(&oversized_plan), placement: 0, unplaced: 0, began: false, sealed: false };
    assert!(emission.next(&oversized_plan, &oversized).unwrap().is_some());
    assert!(emission.next(&oversized_plan, &oversized).is_err());
    let mut empty = small.clone(); empty.elements.clear();
    let empty_result = inference::solve(&empty, &mut || false).unwrap().unwrap();
    let empty_head = Nest2dSnapshot { rules: Nest2dRules { linear: Some(empty.clone()) }, linear_result: None, linear_stage: None };
    let mut emission = LinearEmission { run_id: "empty".into(), source: linear_source_identity(&empty), placement: 0, unplaced: 0, began: false, sealed: false };
    let mut operations = Vec::new();
    while let Some((operation, bytes)) = emission.next(&empty, &empty_result).unwrap() { operations.push({ assert_eq!(operation.encode_op().unwrap(), bytes); operation }); }
    assert_eq!(operations.len(), 2);
    assert!(!linear_publication_conflicts(&empty_head, &operations));
    let large = inference::solve(&input, &mut || false).unwrap().unwrap();
    let large_head = Nest2dSnapshot { rules: Nest2dRules { linear: Some(input.clone()) }, linear_result: None, linear_stage: None };
    let mut emission = LinearEmission { run_id: "large".into(), source: linear_source_identity(&input), placement: 0, unplaced: 0, began: false, sealed: false };
    let mut operations = Vec::new();
    while let Some((operation, bytes)) = emission.next(&input, &large).unwrap() { assert!(bytes.len() <= OPERATION_BYTES_MAX); operations.push({ assert_eq!(operation.encode_op().unwrap(), bytes); operation }); }
    PLACEMENT_CLONES.store(0, std::sync::atomic::Ordering::Relaxed);
    assert!(!linear_publication_conflicts(&large_head, &operations));
    assert_eq!(PLACEMENT_CLONES.load(std::sync::atomic::Ordering::Relaxed), 0);
    let mixed = Nest2dLinearSnapshot { curve: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 6.0]], elements: MIXED_LENGTHS.iter().enumerate().map(|(copy, &length)| Nest2dLinearElement { part_id: "beam".into(), copy: copy as u32, start: [0.0, 0.0], end: [length as f64, 0.0], pinned_distance: None }).collect(), gap: 0.0, priority: Nest2dLinearPriority::LongestFirst };
    let result = inference::solve(&mixed, &mut || false).unwrap().unwrap();
    assert_eq!(result.placements.iter().map(|row| row.instance.copy).collect::<Vec<_>>(), MIXED_PLACED);
    assert_eq!(result.unplaced.iter().map(|row| row.copy).collect::<Vec<_>>(), MIXED_UNPLACED);
    let head = Nest2dSnapshot { rules: Nest2dRules { linear: Some(mixed.clone()) }, linear_result: None, linear_stage: None };
    let mut emission = LinearEmission { run_id: "mixed".into(), source: linear_source_identity(&mixed), placement: 0, unplaced: 0, began: false, sealed: false };
    let mut operations = Vec::new();
    while let Some((operation, bytes)) = emission.next(&mixed, &result).unwrap() { operations.push({ assert_eq!(operation.encode_op().unwrap(), bytes); operation }); }
    assert!(!linear_publication_conflicts(&head, &operations));
    for operation in &mut operations { if let Nest2dMutation::AppendLinearResult(append) = operation { append.placements.swap(0, 1); break; } }
    assert!(linear_publication_conflicts(&head, &operations));
}
'''.replace("ENGINE", str(linear.resolve())).replace("SOURCE", source).replace("RESULT_GUARD", result_guard).replace("FRAME_API", frame_api).replace("CREDIT_STEP", credit_step).replace("SCHEDULE", schedule).replace("ACCEPTANCE", acceptance).replace("BOUNDED_CHUNK", bounded_chunk).replace("OFFSET_GUARD", offset_guard).replace("EMISSION", emission).replace("REVALIDATE", revalidate).replace("LAYOUT_OPS", layout_ops).replace("REFUSE_LAYOUT", refuse_layout).replace("RUN_ID", run_id).replace("OVERSIZED_PLANAR_ID", str(publication["oversizedPlanarIdBytes"])).replace("CHUNK_CHECKS", "\n".join(chunks)).replace("OFFSET_CHECKS", "\n".join(offsets)).replace("CHECKS", "\n".join(checks)).replace("VISIBILITY", visibility)
        .replace("MIXED_LENGTHS", str(publication["mixed"]["lengths"]))
        .replace("MIXED_PLACED", str(publication["mixed"]["placed"]))
        .replace("MIXED_UNPLACED", str(publication["mixed"]["unplaced"]))
        .replace("QUANTUM", str(case["quantum"])).replace("QUANTITY", str(case["quantity"]))
        .replace("PUBLICATIONS", str(publication_count))
        .replace("20_000", str(case["quantity"])).replace("19_996", str(case["unplacedAfterEdit"]))
        .replace("[10.0, 0.0]", f'[{case["initialLength"]}.0, 0.0]')
        .replace("[1.0, 0.0]", f'[{case["elementLength"]}.0, 0.0]')
        .replace("= 4.0", f'= {case["editedLength"]}.0')
        .replace("placements.len(), 4", f'placements.len(), {case["placedAfterEdit"]}')
        .replace("advance(8)", f'advance({case["quantum"]})')
        .replace("(8, ", f'({case["quantum"]}, ')
        .replace("distance, 0.5", f'distance, {case["firstDistance"]}'))
    binary = work / "check"
    subprocess.run([str(rust), "--edition=2021", "--extern", f"semio_s_plugin_nest_foundation={lib}", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Linear progress, cancellation, 20,000-element solve and publication/revalidation passed with a fake mutation codec.")
