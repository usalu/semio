from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = Path.cwd()
engine = next(root.glob('✏️s/*/🪺️nest/⚙️engine'))
tool = next(root.glob('✏️s/*/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest'))
fixture = json.loads((tool / '🧪️tests/🧫️fixtures/🔣️drag-pin.json').read_text())['base']
rebind_law = json.loads((tool / '🧪️tests/🧫️fixtures/sheet-rebind-preview.json').read_text())['supersession']
job = (tool / '🏃️job/🦀️.rs').read_text()
assert 'session: Nest2dNestSession::new_retained(' in job
assert 'quanta >= QUANTA_PER_TICK || cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled()' in job
assert 'self.linear.is_none() && preparing_sheet' in job
assert 'self.session.has_pending_base() || self.session.preparation_progress().is_some()' in job
with sqlite3.connect(':memory:') as oracle:
    oracle.execute('create table parts (quantity integer)')
    oracle.executemany('insert into parts values (?)', [(row['quantity'],) for row in fixture['parts']])
    assert oracle.execute('select sum(quantity) from parts').fetchone()[0] == 4
    assert len(fixture['stock']) + len(fixture['parts']) == 3
    assert oracle.execute('select ? < ?', (rebind_law['pendingWidth'], rebind_law['restoredWidth'])).fetchone()[0] == 1
    assert oracle.execute('select count(*) from json_each(?) where value < ?', (json.dumps(rebind_law['cuts']), rebind_law['copies'] * 3)).fetchone()[0] == len(rebind_law['cuts'])

generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = Path(scratch)
    rustc = ['rustup', 'run', 'stable', 'rustc', '--edition', '2021', '-L', f'dependency={path}']
    crates = {}
    for folder, name in [('🏛️foundation', 'foundation'), ('🔷️geometry', 'geometry'), ('◻️planar', 'planar')]:
        package = f'semio_s_plugin_nest_{name}'
        output = path / f'lib{package}.rlib'
        deps = [arg for dependency, library in crates.items() for arg in ('--extern', f'{dependency}={library}')]
        features = ['--cfg', 'feature="sabotage"'] if name == 'geometry' else []
        subprocess.run(rustc + ['--crate-type', 'rlib', '--crate-name', package, str(engine / folder / '🦀️.rs'), *features, *deps, '-o', str(output)], check=True)
        crates[package] = output
    source = path / 'test.rs'
    source.write_text(r'''#![allow(dead_code)]
extern crate self as semio_s_plugin_nest_engine;
pub use semio_s_plugin_nest_planar as planar;
use planar::*;
use std::sync::Arc;
mod schema { pub mod snapshot {
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)] pub struct Nest2dInstanceKey { pub part_id: String, pub copy: u32 }
    #[derive(Clone, Debug, Default, PartialEq)] pub struct Nest2dPose { pub x: f64, pub y: f64, pub angle: f64, pub mirrored: bool }
    #[derive(Clone, Debug, PartialEq)] pub struct Nest2dPlacement { pub part_id: String, pub copy: u32, pub stock_id: String, pub stock_copy: u32, pub pose: Nest2dPose, pub pinned: bool }
    impl Nest2dPlacement { pub fn key(&self) -> Nest2dInstanceKey { Nest2dInstanceKey { part_id: self.part_id.clone(), copy: self.copy } } }
    #[derive(Clone, Debug, Default, PartialEq)] pub struct Nest2dPart { pub label: Option<String>, pub id: String, pub outline: u32, pub holes: u32, pub quantity: u32, pub priority: i32, pub value: u32, pub orientation: u32, pub mirrorable: u32, pub grain_degrees: u32, pub material: u32, pub thickness: u32, pub spacing: u32, pub allowed_stock_ids: u32, pub group: u32, pub minimum_grade: u32 }
    pub type Part=Nest2dPart;
    #[derive(Clone, Debug, Default, PartialEq)] pub struct Nest2dStock { pub label: Option<String>, pub id: String, pub outline: f64, pub holes: u32, pub zones: u32, pub quantity: u32, pub cost: u32, pub material: u32, pub thickness: u32, pub grain_degrees: u32, pub remnant: u32, pub margin: u32 }
    pub type Stock=Nest2dStock;
    #[derive(Clone, Debug, PartialEq)] pub struct Rules { pub seed: u64 }
    #[derive(Clone, Debug, PartialEq)] pub struct Nest2dSnapshot { pub parts: Vec<Part>, pub stock: Vec<Stock>, pub rules: Rules, pub placements: Vec<Nest2dPlacement>, pub waiting_reservations: Vec<Nest2dInstanceKey> }
}}
use schema::snapshot::*;
mod mutations {
    use super::*;
    pub struct Move { pub placements: Vec<Nest2dPlacement> }
    pub enum Nest2dMutation { MovePlacements(Move), Other }
}
mod inferences {
    use super::*;
    pub struct Nest2dViolation { pub instances: Vec<Nest2dInstanceKey> }
    pub mod conversion {
        use super::*;
        pub struct ProblemPreparation<S> { source: S, phase: u8 }
        impl<S: std::borrow::Borrow<Nest2dSnapshot>> ProblemPreparation<S> {
            pub fn new(source: S) -> Self { Self { source, phase: 0 } }
            pub fn advance_until(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Option<PlanarProblem> {
                while self.phase < 3 {
                    self.phase += 1;
                    if self.phase == 3 { should_yield(); return Some(problem(self.source.borrow())); }
                    if should_yield() { return None; }
                }
                None
            }
        }
        pub struct ProblemPreparationRetirement<S>(Option<ProblemPreparation<S>>);
        impl<S> ProblemPreparation<S> {
            pub fn into_retirement(self) -> ProblemPreparationRetirement<S> { ProblemPreparationRetirement(Some(self)) }
        }
        impl<S> ProblemPreparationRetirement<S> {
            pub fn advance(&mut self, budget: usize) -> (usize, bool) {
                if budget == 0 { return (0, false); }
                (usize::from(self.0.take().is_some()), true)
            }
        }
        pub fn problem(d: &Nest2dSnapshot) -> PlanarProblem {
            PlanarProblem { parts: d.parts.iter().map(|p| PlanarPart { outline: Contour::rectangle(10.0, 10.0), quantity: p.quantity, ..Default::default() }).collect(), stock: d.stock.iter().map(|s| PlanarStock::rectangle(s.outline, 60.0)).collect(), rules: PlanarRules::default() }
        }
        pub fn instance_id(d: &Nest2dSnapshot, k: &Nest2dInstanceKey) -> Option<InstanceId> { let i = d.parts.iter().position(|p| p.id == k.part_id && k.copy < p.quantity)?; Some(InstanceId::new(i as u32, k.copy)) }
        pub fn instance_key(d: &Nest2dSnapshot, i: InstanceId) -> Option<Nest2dInstanceKey> { Some(Nest2dInstanceKey { part_id: d.parts.get(i.part as usize)?.id.clone(), copy: i.copy }) }
        pub fn stock_id(d: &Nest2dSnapshot, id: &str, copy: u32) -> Option<StockId> { Some(StockId::new(d.stock.iter().position(|s| s.id == id)? as u32, copy)) }
        pub fn engine_pose(p: &Nest2dPose) -> PlanarPose { PlanarPose { x: p.x, y: p.y, angle: p.angle, mirrored: p.mirrored } }
        pub fn engine_placement(d: &Nest2dSnapshot, r: &Nest2dPlacement) -> Option<PlanarPlacement> { Some(PlanarPlacement { instance: instance_id(d, &r.key())?, stock: stock_id(d, &r.stock_id, r.stock_copy)?, pose: engine_pose(&r.pose), hold: if r.pinned { Hold::Pinned } else { Hold::Free } }) }
        pub fn engine_placements(d: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> Vec<PlanarPlacement> { rows.iter().filter_map(|r| engine_placement(d, r)).collect() }
        pub fn document_placement(d: &Nest2dSnapshot, p: &PlanarPlacement) -> Option<Nest2dPlacement> { Some(Nest2dPlacement { part_id: d.parts.get(p.instance.part as usize)?.id.clone(), copy: p.instance.copy, stock_id: d.stock.get(p.stock.stock as usize)?.id.clone(), stock_copy: p.stock.copy, pose: Nest2dPose { x: p.pose.x, y: p.pose.y, angle: p.pose.angle, mirrored: p.pose.mirrored }, pinned: p.hold == Hold::Pinned }) }
        pub fn same_pose(a: &Nest2dPlacement, b: &Nest2dPlacement) -> bool { a.stock_id == b.stock_id && a.stock_copy == b.stock_copy && a.pose == b.pose }
        pub fn violation(d: &Nest2dSnapshot, v: &Violation) -> Nest2dViolation { Nest2dViolation { instances: v.instances.iter().filter_map(|i| instance_key(d, *i)).collect() } }
    }
}
#[path = "SESSION"] mod session;
fn main() {
    let mut doc = Nest2dSnapshot { parts: vec![Part { id: "panel".into(), quantity: 3, priority: 0, ..Default::default() }, Part { id: "square".into(), quantity: 1, priority: 0, ..Default::default() }], stock: vec![Stock { id: "sheet".into(), outline: 120.0, ..Default::default() }], rules: Rules { seed: 7 }, placements: vec![], waiting_reservations: vec![] };
    let mut run = session::Nest2dNestSession::new_retained(Arc::new(doc.clone()), &[]);
    assert_eq!(run.preparation_progress(), Some(0));
    assert!(!run.is_exhausted());
    assert!(run.step(&mut || true));
    assert_eq!(run.preparation_progress(), Some(1));
    let held = Nest2dPlacement { part_id: "square".into(), copy: 0, stock_id: "sheet".into(), stock_copy: 0, pose: Nest2dPose { x: 70.0, ..Default::default() }, pinned: false };
    let mut invalid = held.clone(); invalid.pose.x = f64::NAN;
    let mut invalid_doc = doc.clone(); invalid_doc.placements = vec![invalid];
    let mut failed = session::Nest2dNestSession::new_retained(Arc::new(invalid_doc), &[]);
    for _ in 0..256 { if failed.refusal().is_some() { break; } failed.step(&mut || true); }
    assert_eq!(failed.refusal(), Some("invalid-pose"));
    assert!(failed.has_input());
    assert_eq!(failed.preparation_progress(), Some(0));
    failed.step(&mut || true);
    assert_eq!(failed.preparation_progress(), Some(1));
    for _ in 0..512 { if !failed.has_input() { break; } failed.step(&mut || true); }
    assert!(!failed.has_input());
    assert_eq!(failed.refusal(), Some("invalid-pose"));
    assert!(failed.is_exhausted());
    run.hold(vec![held.clone()]);
    doc.stock[0].outline = 125.0;
    run.rebind(Arc::new(doc.clone()));
    run.step(&mut || true);
    assert_eq!(run.preparation_progress(), Some(1));
    assert_eq!(run.live_rows(), vec![held.clone()]);
    run.hold(vec![held.clone()]);
    run.step(&mut || true);
    assert_eq!(run.preparation_progress(), Some(2));
    for _ in 0..128 { if run.preparation_progress().is_none() { break; } run.step(&mut || true); }
    assert_eq!(run.preparation_progress(), None);
    assert_eq!(run.refusal(), None);
    assert_eq!(run.live_rows(), vec![held.clone()]);
    assert!(run.best_rows().is_empty());
    run.hold(vec![]);
    for _ in 0..100 { run.step(&mut || true); }
    assert!(run.best_rows().iter().any(|r| r.key() == held.key()));
    assert_eq!(doc.stock[0].outline, 125.0);
    let mut fixed = held.clone();
    fixed.pinned = true;
    let mut source = doc.clone();
    source.placements = vec![fixed.clone()];
    let mut retargeted = session::Nest2dNestSession::new_retained(Arc::new(source.clone()), &[]);
    for _ in 0..128 { if retargeted.preparation_progress().is_none() { break; } retargeted.step(&mut || true); }
    assert_eq!(retargeted.live_rows(), vec![fixed.clone()]);
    source.stock[0].outline = 135.0;
    retargeted.rebind(Arc::new(source.clone()));
    assert!(retargeted.step(&mut || true));
    assert!(retargeted.has_pending_base());
    assert_eq!(retargeted.preparation_progress(), Some(1));
    source.stock[0].label = Some("new label on pending shape".into());
    retargeted.rebind(Arc::new(source.clone()));
    assert!(retargeted.step(&mut || true));
    assert_eq!(retargeted.preparation_progress(), Some(2));
    source.stock[0].outline = 150.0;
    let latest = Arc::new(source.clone());
    retargeted.rebind(Arc::clone(&latest));
    assert!(retargeted.step(&mut || true));
    assert!(retargeted.has_pending_base());
    for _ in 0..256 { if retargeted.preparation_progress().is_none() && !retargeted.has_pending_base() { break; } retargeted.step(&mut || true); }
    assert!(!retargeted.has_pending_base());
    assert_eq!(retargeted.preparation_progress(), None);
    assert!(Arc::ptr_eq(retargeted.base(), &latest));
    assert_eq!(retargeted.live_rows(), vec![fixed.clone()]);
    assert_eq!(retargeted.refusal(), None);
    assert_eq!(retargeted.live_rows(), session::Nest2dNestSession::new(latest, &[]).live_rows());
    source.stock[0].outline = RESTORED_WIDTH;
    source.parts[0].quantity = SUPERSEDED_COPIES;
    let original = Arc::new(source);
    for cut in SUPERSESSION_CUTS {
        let mut run = session::Nest2dNestSession::new_retained(Arc::clone(&original), &[]);
        for _ in 0..256 { if run.preparation_progress().is_none() { break; } run.step(&mut || true); }
        let mut temporary_target = (*original).clone();
        temporary_target.stock[0].outline = PENDING_WIDTH;
        run.rebind(Arc::new(temporary_target));
        for _ in 0..cut {
            assert!(run.has_pending_base(), "replacement completed before cut {}", cut);
            run.step(&mut || true);
        }
        assert!(run.has_pending_base());
        run.rebind(Arc::clone(&original));
        for _ in 0..512 { if run.preparation_progress().is_none() && !run.has_pending_base() { break; } run.step(&mut || true); }
        assert!(!run.has_pending_base());
        assert_eq!(run.preparation_progress(), None);
        assert!(Arc::ptr_eq(run.base(), &original));
        assert!(run.live_rows().contains(&fixed));
        assert_eq!(run.refusal(), None);
    }
    let unchanged = doc.clone();
    let mut cancelled = session::Nest2dNestSession::new_retained(Arc::new(doc.clone()), &[]);
    cancelled.step(&mut || true);
    drop(cancelled);
    assert_eq!(doc, unchanged);
    doc.stock[0].outline = 0.0;
    let mut refused = session::Nest2dNestSession::new_retained(Arc::new(doc.clone()), &[]);
    for _ in 0..128 { if refused.is_exhausted() { break; } refused.step(&mut || true); }
    assert!(refused.refusal().is_some());
    doc.stock[0].outline = 125.0;
    refused.rebind(Arc::new(doc));
    refused.step(&mut || true);
    assert_eq!(refused.preparation_progress(), Some(1));
    for _ in 0..128 { if refused.preparation_progress().is_none() { break; } refused.step(&mut || true); }
    assert_eq!(refused.refusal(), None);
}'''.replace('SUPERSESSION_CUTS', str(rebind_law['cuts']))
    .replace('SESSION', str((tool / '🧠️session/🦀️.rs').resolve()))
    .replace('SUPERSEDED_COPIES', str(rebind_law['copies']))
    .replace('PENDING_WIDTH', str(rebind_law['pendingWidth']))
    .replace('RESTORED_WIDTH', str(rebind_law['restoredWidth'])))
    executable = path / 'test'
    deps = [arg for name, library in crates.items() for arg in ('--extern', f'{name}={library}')]
    subprocess.run(rustc + [str(source), *deps, '-o', str(executable)], check=True)
    subprocess.run([executable], check=True)
    public_tests = engine / '◻️planar/🧪️tests/🎯️behaviour/🧭️session/🦀️.rs'
    test_binary = path / 'planar-session-laws'
    subprocess.run(rustc + ['--test', '--crate-name', 'planar_session_laws', str(public_tests), *deps, '-o', str(test_binary)], check=True)
    subprocess.run([str(test_binary), '--test-threads', '1'], check=True)
    pin_module = tool.parent.parent.parent.parent / '🧮️operations/📌️pin-audit/🦀️.rs'
    cases = json.loads((pin_module.parent / '🧪️tests/🧫️fixtures/frames.json').read_text())
    lines = []
    with sqlite3.connect(':memory:') as oracle:
        oracle.executescript('create table placed (id integer primary key, x real); create table pins (id integer primary key, x real);')
        pairs = 'select a.id,b.id from placed a join placed b on a.id<b.id and abs(a.x-b.x)<10'
        for case in cases:
            expected = 'accepted'
            for frame in ('committed','displayed'):
                oracle.executescript('delete from placed;delete from pins;')
                oracle.executemany('insert into placed values (?,?)',case[frame])
                oracle.executemany('insert into pins values (?,?)',case['adopted'])
                before = set(oracle.execute(pairs))
                oracle.execute('insert or replace into placed select * from pins')
                after = set(oracle.execute(pairs))
                changed = {row[0] for row in case['adopted']}
                if any(pair not in before or changed.intersection(pair) for pair in after):
                    expected = frame
                    break
            assert expected == case['expected'],case
            inputs = [', '.join(f'({row[0]}, {float(row[1])})' for row in case[key]) for key in ('committed','displayed','adopted')]
            rust_rows = ', '.join(f'&[{row}]' for row in inputs)
            lines.append(f'    check(Arc::clone(&auditor),{rust_rows}, {json.dumps(expected)});')
    conversion = tool.parent.parent.parent.parent.parent / '🧬️schema/💡️inferences/🔄️conversion/🦀️.rs'
    conversion_text = conversion.read_text()
    def block(marker):
        start = conversion_text.index(marker)
        brace = conversion_text.index('{',start)
        depth, end = 1, brace + 1
        while depth:
            depth += (conversion_text[end]=='{') - (conversion_text[end]=='}')
            end += 1
        return conversion_text[start:end]
    placement_index = '#[derive(Default)]' + block('pub struct PlacementIndex') + '\n' + block('impl<K: Ord + std::borrow::Borrow<str>> PlacementIndex') + '\n' + block('fn engine_placement_at(')
    source = path / 'pin-check.rs'
    source.write_text(r'''
extern crate self as semio_s_plugin_nest_engine;
extern crate self as semio_s_artifact_nest_2d_mut_any;
pub use semio_s_plugin_nest_planar as planar;
use planar::*;
use std::sync::Arc;
#[path = MODULE]
mod pin_audit;
use pin_audit::*;
mod schema { pub mod snapshot {
    #[derive(Clone, Debug, PartialEq, Eq)] pub struct Nest2dInstanceKey{pub part_id:String,pub copy:u32}
    #[derive(Clone, Debug, PartialEq)] pub struct Nest2dPose{pub x:f64,pub y:f64,pub angle:f64,pub mirrored:bool}
    #[derive(Clone, Debug, PartialEq)] pub struct Nest2dPlacement{pub part_id:String,pub copy:u32,pub stock_id:String,pub stock_copy:u32,pub pose:Nest2dPose,pub pinned:bool}
    impl Nest2dPlacement { pub fn key(&self)->Nest2dInstanceKey{Nest2dInstanceKey{part_id:self.part_id.clone(),copy:self.copy}} }
    pub struct InventoryRow {pub id:String,pub quantity:u32}
    pub struct Nest2dSnapshot {pub parts:Vec<InventoryRow>,pub stock:Vec<InventoryRow>,pub placements:Vec<Nest2dPlacement>}
    pub struct PackingSourcePreparation<S>(Option<S>);
    impl<S> PackingSourcePreparation<S>{
        pub fn new(source:S)->Self{Self(Some(source))}
        pub fn advance(&mut self, budget:usize)->Option<String>{
            if budget==0{return None}
            self.0.take().map(|_|"captured-source".to_string())
        }
    }
}}
pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema { pub mod mutations { pub mod change_copy_states {
    use crate::schema::snapshot::{Nest2dInstanceKey,Nest2dPlacement};
    #[derive(Clone)] pub enum CopyState2d { Waiting, Placed { placement:Nest2dPlacement } }
    #[derive(Clone)] pub struct CopyStateChange { pub key:Nest2dInstanceKey,pub expected:CopyState2d,pub replacement:CopyState2d }
    #[derive(Clone)] pub struct ChangeCopyStates {pub changes:Vec<CopyStateChange>,pub packing_source:Option<String>}
}}}}}}}
mod inferences { pub mod conversion {
    use std::collections::BTreeMap;
    use crate::{planar::*,schema::snapshot::{Nest2dPlacement,Nest2dPose}};
    fn engine_pose(p:&Nest2dPose)->PlanarPose{PlanarPose{x:p.x,y:p.y,angle:p.angle.to_radians(),mirrored:p.mirrored}}
    PLACEMENT_INDEX
    pub struct ProblemPreparation<S>(Option<S>);
    impl<S:std::borrow::Borrow<crate::schema::snapshot::Nest2dSnapshot>> ProblemPreparation<S>{
        pub fn new(source:S)->Self{Self(Some(source))}
        pub fn advance(&mut self, budget:usize)->Option<PlanarProblem>{
            if budget==0{return None}
            self.0.take().map(|source| {
                let snapshot=source.borrow();
                PlanarProblem { parts: snapshot.parts.iter().map(|row| PlanarPart{outline:Contour::rectangle(10.,10.),quantity:row.quantity,..Default::default()}).collect(),
                    stock: snapshot.stock.iter().map(|_|PlanarStock::rectangle(90.,45.)).collect(), rules:Default::default() }
            })
        }
    }
}}
use schema::snapshot::*;
use standards::v1::subsets::any::schema::mutations::change_copy_states::*;
fn check(auditor: Arc<Auditor>, committed: &[(u32,f64)], displayed: &[(u32,f64)], adopted: &[(u32,f64)], expected: &str) {
    let rows = |source: &[(u32,f64)], hold| source.iter().map(|&(copy,x)| PlanarPlacement {
        instance: InstanceId::new(0,copy), stock: StockId::new(0,0), pose: PlanarPose { x, ..Default::default() }, hold,
    }).collect();
    for budget in [1,2,7] {
        let mut audit = PinAudit::new(Arc::clone(&auditor), rows(committed,Hold::Free), rows(displayed,Hold::Free), rows(adopted,Hold::Pinned));
        assert_eq!(audit.advance(0),0);
        let mut turns = 0;
        while audit.verdict().is_none() {
            assert!((1..=budget).contains(&audit.advance(budget)));
            turns += 1;
            assert!(turns < 50000);
        }
        let verdict = match audit.verdict().unwrap() {
            PinAuditVerdict::Accepted => "accepted",
            PinAuditVerdict::Refused { frame, violation } => {
                assert_eq!(violation.kind, ViolationKind::Overlap);
                match frame { PinFrame::Committed => "committed", PinFrame::Displayed => "displayed" }
            }
        };
        assert_eq!(verdict,expected);
        assert_eq!(audit.advance(1),0);
        let document_rows = |rows:&[(u32,f64)], pinned| rows.iter().map(|&(copy,x)| Nest2dPlacement{
            part_id:"part".into(),copy,stock_id:"sheet".into(),stock_copy:0,pose:Nest2dPose{x,y:0.,angle:0.,mirrored:false},pinned,
        }).collect::<Vec<_>>();
        let source = Arc::new(Nest2dSnapshot{parts:vec![InventoryRow{id:"part".into(),quantity:3}],
            stock:vec![InventoryRow{id:"sheet".into(),quantity:1}],placements:document_rows(committed,false)});
        let changes = document_rows(adopted,true).into_iter().map(|placement|{
            let expected = source.placements.iter().find(|row| row.key()==placement.key()).cloned()
                .map_or(CopyState2d::Waiting,|placement|CopyState2d::Placed{placement});
            CopyStateChange{key:placement.key(),expected,replacement:CopyState2d::Placed{placement}}
        }).collect();
        let batch = ChangeCopyStates{changes,packing_source:None};
        let mut validation = PinValidation::new(Arc::clone(&source),document_rows(displayed,false),batch.clone());
        assert!(validation.advance(0).unwrap().is_none());
        let outcome = loop { if let Some(outcome)=validation.advance(budget).unwrap(){break outcome} };
        match outcome {
            PinValidationOutcome::Accepted(batch) => {
                assert_eq!(expected,"accepted");
                assert_eq!(batch.packing_source.as_deref(),(!adopted.is_empty()).then_some("captured-source"));
            }
            PinValidationOutcome::Refused { frame, violation } => {
                assert_eq!(expected,match frame { PinFrame::Committed => "committed", PinFrame::Displayed => "displayed" });
                assert_eq!(violation.kind,ViolationKind::Overlap);
            }
        }
        let mut input = PinAuditInput::new(source,document_rows(displayed,false),batch);
        assert!(input.advance(0).unwrap().is_none());
        let (batch,prepared)=loop{if let Some(done)=input.advance(budget).unwrap(){break done}};
        assert_eq!(batch.changes.len(),adopted.len());
        assert_eq!(prepared.has_adoptions(),!adopted.is_empty());
        let mut audit = prepared.start(Arc::clone(&auditor));
        while audit.verdict().is_none() { assert!(audit.advance(budget)>0); }
        let verdict = match audit.verdict().unwrap() {
            PinAuditVerdict::Accepted => "accepted",
            PinAuditVerdict::Refused { frame, .. } => match frame { PinFrame::Committed => "committed", PinFrame::Displayed => "displayed" },
        };
        assert_eq!(verdict,expected);
    }
}
fn cancellation(problem: &PlanarProblem) {
    let make = |auditor: Arc<Auditor>| {
        let row = |copy, x, hold| PlanarPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: PlanarPose { x, ..Default::default() }, hold };
        PinAudit::new(auditor, vec![row(0, 0.0, Hold::Free)], vec![row(0, 40.0, Hold::Free)], vec![row(1, 20.0, Hold::Pinned)])
    };
    let mut trace: [std::collections::BTreeMap<PinAuditPhase, Vec<usize>>; 2] = Default::default();
    let mut audit = make(Arc::new(Auditor::new(problem)));
    let mut turn = 0;
    while audit.verdict().is_none() {
        if let Some((frame, phase)) = audit.progress() { trace[usize::from(frame == PinFrame::Displayed)].entry(phase).or_default().push(turn); }
        assert_eq!(audit.advance(1), 1);
        turn += 1;
        assert!(turn < 50000);
    }
    assert_eq!(audit.verdict(), Some(&PinAuditVerdict::Accepted));
    for (index, phases) in trace.iter().enumerate() {
        for phase in [PinAuditPhase::Overlay, PinAuditPhase::BaselineSeats, PinAuditPhase::BaselinePairs, PinAuditPhase::BaselineRetire, PinAuditPhase::CandidateSeats, PinAuditPhase::CandidatePairs, PinAuditPhase::CandidateRetire, PinAuditPhase::Compare] {
            let positions = phases.get(&phase).expect("every frame phase was exercised");
            let cuts = [positions[0], positions[positions.len()/2], *positions.last().unwrap()];
            for cut in cuts {
                for budget in [1, 7] {
                let owner = Arc::new(Auditor::new(problem));
                let weak = Arc::downgrade(&owner);
                let mut audit = make(Arc::clone(&owner));
                drop(owner);
                assert_eq!(audit.advance(cut), cut);
                assert_eq!(audit.frame(), Some(if index == 0 { PinFrame::Committed } else { PinFrame::Displayed }));
                assert_eq!(audit.progress().map(|(_, current)| current), Some(phase));
                let mut retirement = audit.into_retirement();
                assert_eq!(retirement.advance(0), (0, false));
                let mut turns = 0;
                loop {
                    let (spent, done) = retirement.advance(budget);
                    assert!(spent <= budget);
                    if done { break; }
                    assert!(spent > 0);
                    turns += 1;
                    assert!(turns < 50000);
                }
                assert_eq!(retirement.advance(1), (0, true));
                assert!(weak.upgrade().is_some());
                drop(retirement);
                assert!(weak.upgrade().is_none());
                }
            }
        }
    }
    for (adopted_x, expected) in [(None, "accepted"), (Some(0.0), "refused")] {
        let row = |copy, x, hold| PlanarPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: PlanarPose { x, ..Default::default() }, hold };
        let adopted = adopted_x.into_iter().map(|x| row(1, x, Hold::Pinned)).collect();
        let mut audit = PinAudit::new(Arc::new(Auditor::new(problem)), vec![row(0, 0.0, Hold::Free)], vec![row(0, 40.0, Hold::Free)], adopted);
        while audit.verdict().is_none() { assert!(audit.advance(7) > 0); }
        assert_eq!(matches!(audit.verdict(), Some(PinAuditVerdict::Accepted)), expected == "accepted");
        let mut retirement = audit.into_retirement();
        while !retirement.advance(7).1 {}
        assert_eq!(retirement.advance(1), (0, true));
    }
}
fn main() {
    let problem = PlanarProblem { parts: vec![PlanarPart { outline: Contour::rectangle(10.,10.), quantity: 3, ..Default::default() }],
        stock: vec![PlanarStock::rectangle(90.,45.)], rules: Default::default() };
    let auditor=Arc::new(Auditor::new(&problem));
    let rows = (0..3).map(|copy| PlanarPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: PlanarPose::default(), hold: Hold::Free }).collect::<Vec<_>>();
    let mut unread = Arc::clone(&auditor).prepare_owned_check(rows.into_iter()).into_retirement();
    assert_eq!(unread.advance_input(0), (0, false));
    for _ in 0..3 { assert_eq!(unread.advance_input(1), (1, false)); }
    assert_eq!(unread.advance_input(1), (0, true));
    assert_eq!(unread.advance_input(1), (0, true));
    cancellation(&problem);
VECTORS
}
'''.replace('MODULE',json.dumps(str(pin_module.resolve()),ensure_ascii=False)).replace('VECTORS',chr(10).join(lines)).replace('PLACEMENT_INDEX',placement_index))
    pin_check = path / 'pin-check'
    subprocess.run(rustc + [str(source), *deps, '-o', str(pin_check)], check=True)
    subprocess.run([str(pin_check)], check=True)
print('Passed SQLite fixtures, retained two-frame pin checks, and real session with real planar engine. Document conversion in the session fixture is a focused stub.')
