from pathlib import Path
import json
import sqlite3
import struct
import subprocess
import tempfile

engine = next(Path.cwd().glob('✏️s/*/🪺️nest/⚙️engine'))
fixture = json.loads((engine / '◻️planar/🧪️tests/🎯️behaviour/curve-tolerance-budget.json').read_text())
reuse = json.loads((engine / '◻️planar/🧪️tests/🎯️behaviour/shared-stock-orientations.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    for case in fixture:
        fits, = oracle.execute(
            'select (2 * ? * sin(pi() / (4 * 256)) * sin(pi() / (4 * 256))) <= ?',
            (case['radius'], case['tolerance']),
        ).fetchone()
        assert bool(fits) is case['fits'], case
    distinct, = oracle.execute(
        'with recursive angles(a) as (values(0) union all select a + ? from angles where a + ? < 360) select count(*) * 2 from angles',
        (reuse['angleStepDegrees'], reuse['angleStepDegrees']),
    ).fetchone()
    assert distinct == reuse['expectedOrientations']
    oracle.executescript('create table stock_map(old integer primary key, new integer); insert into stock_map values (0, 1), (1, 0); create table pins(part integer, copy integer, stock integer, x real, y real);')
    oracle.execute('insert into pins values (0, 0, 0, ?, ?)', reuse['pinPose'])
    remapped = oracle.execute('select pins.part, pins.copy, stock_map.new, pins.x + 1, pins.y from pins join stock_map on stock_map.old = pins.stock').fetchone()
    assert remapped == (0, 0, 1, reuse['pinPose'][0] + 1, reuse['pinPose'][1])
    world_units, = oracle.execute('select sum(quantity) + count(*) + 1 from (select 5 as quantity union all select 2)').fetchone()
    assert world_units == 10
    replay_units, = oracle.execute('select 2 * (4 + 2) + (5 + 2) + (5 + 2 - 1)').fetchone()
    oracle.executescript('create table pending(id integer, priority integer, density real, size real); insert into pending values (0,0,1.0,4.0),(1,0,1.0,4.0),(2,2,0.5,2.0),(3,0,0.25,8.0),(4,0,1.0,3.0);')
    pending_order = ','.join(str(row[0]) for row in oracle.execute('select id from pending order by priority, density, size, id desc'))
    empty_retire_units, = oracle.execute('select 1 + 1 + 4 + (4 + 1 + 1) + (4 + 1)').fetchone()
    invalid_coordinate, = oracle.execute('select ? is null', (float('nan'),)).fetchone()
    assert invalid_coordinate == 1

checkpoint_bytes = ','.join(str(byte) for byte in struct.pack('<BQd', 0xA5, 0x0123456789ABCDEF, -12.5))
vectors = ','.join(f'({float(c["radius"])}, {float(c["tolerance"])}, {str(c["fits"]).lower()})' for c in fixture)
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = Path(scratch)
    rustc = ['rustup', 'run', 'stable', 'rustc', '--edition', '2021', '-L', f'dependency={path}']
    crates = {}
    for folder, name in [('🏛️foundation', 'foundation'), ('🔷️geometry', 'geometry'), ('◻️planar', 'planar')]:
        package = f'semio_s_plugin_nest_{name}'
        output = path / f'lib{package}.rlib'
        dependencies = [arg for dependency, library in crates.items() for arg in ('--extern', f'{dependency}={library}')]
        subprocess.run(rustc + ['--crate-type', 'rlib', '--crate-name', package, str(engine / folder / '🦀️.rs'), *dependencies, '-o', str(output)], check=True)
        crates[package] = output

    program = """use semio_s_plugin_nest_planar::*;
use semio_s_plugin_nest_geometry::{compiled::{Model, ModelPreparation}, shape::flatten};
use std::sync::Arc;

fn main() {
    let mut order = semio_s_plugin_nest_foundation::pending::PendingOrder::default();
    for (index, priority, density, size) in [(0,0,1.0,4.0),(1,0,1.0,4.0),(2,2,0.5,2.0),(3,0,0.25,8.0),(4,0,1.0,3.0)] { order.insert(index, priority, density, size); }
    assert_eq!(std::iter::from_fn(|| order.pop()).collect::<Vec<_>>(), vec![PENDING_ORDER]);
    let retirement_problem = PlanarProblem { parts: vec![PlanarPart { outline: Contour::rectangle(10.0, 10.0), ..Default::default() }], stock: vec![PlanarStock::rectangle(50.0, 50.0)], rules: PlanarRules::default() };
    let mut retirement = PlanarNester::new(retirement_problem.clone(), &[], 1).unwrap().into_world_retirement();
    for i in 0..EMPTY_RETIRE_UNITS {
        assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::WorldsPending));
        assert_eq!(retirement.advance(1), (1, i + 1 == EMPTY_RETIRE_UNITS));
    }
    assert_eq!(retirement.advance_model(0), (0, SolverModelRetirementStatus::Working));
    while retirement.advance_model(2).1 != SolverModelRetirementStatus::Complete {}
    let seated = PlanarPlacement { instance: InstanceId::new(0, 0), stock: StockId::new(0, 0), pose: PlanarPose { x: 5.0, y: 5.0, ..Default::default() }, hold: Hold::Pinned };
    let mut retirement = PlanarNester::new(retirement_problem, &[seated], 1).unwrap().into_world_retirement();
    let mut retired = 0;
    loop { let (spent, done) = retirement.advance(3); assert!(spent <= 3); retired += spent; if done { break; } assert!(spent > 0); }
    assert!(retired > EMPTY_RETIRE_UNITS);
    assert_eq!(retirement.advance_model(0), (0, SolverModelRetirementStatus::Working));
    let mut writer = semio_s_plugin_nest_foundation::checkpoint::Writer::default();
    writer.byte(0xA5); writer.int(0x0123456789ABCDEF); writer.real(-12.5);
    assert_eq!(writer.0, [CHECKPOINT_BYTES]);
    let mut reader = semio_s_plugin_nest_foundation::checkpoint::Reader(&writer.0);
    assert_eq!(reader.byte().unwrap(), 0xA5); assert_eq!(reader.int().unwrap(), 0x0123456789ABCDEF); assert_eq!(reader.real().unwrap(), -12.5);
    assert_eq!(reader.byte().unwrap_err(), NestRefusal::Checkpoint { reason: "truncated" });
    for (radius, tolerance, fits) in [VECTORS] {
        let contour = Contour { start: [-radius, 0.0], edges: vec![Edge::Arc { to: [radius, 0.0], bulge: 1.0 }] };
        let (display, curved) = flatten(&contour, tolerance);
        assert!(curved && display.len() <= 257 && display.len() >= 3);
        assert!(display.iter().all(|p| ((p[0] * p[0] + p[1] * p[1]).sqrt() - radius).abs() <= radius * 1e-12));
        let input = PlanarProblem {
            parts: vec![PlanarPart { outline: Contour::rectangle(1.0, 1.0), quantity: 1, ..PlanarPart::default() }],
            stock: vec![PlanarStock { outline: contour, ..PlanarStock::default() }],
            rules: PlanarRules { tolerance, work_limit: Some(100), ..PlanarRules::default() },
        };
        let result = PlanarNester::new(input, &[], 0);
        if fits {
            assert!(result.is_ok(), "{:?}", result.err());
        } else {
            let refusal = result.err().unwrap();
            assert_eq!(refusal.id(), "curve-tolerance-budget");
            assert_eq!(refusal, NestRefusal::InvalidStock { stock: 0, reason: "curve-tolerance-budget" });
        }
    }

    let mut input = PlanarProblem {
        parts: vec![PlanarPart { outline: Contour::rectangle(10.0, 5.0), quantity: 1, rotation: Rotation::Step((ANGLE_STEP as f64).to_radians()), mirrorable: true, ..PlanarPart::default() }],
        stock: vec![PlanarStock::rectangle(WIDTH0, 80.0), PlanarStock::rectangle(WIDTH1, 80.0)],
        rules: PlanarRules::default(),
    };
    let first = Model::new(input.clone()).unwrap();
    input.stock[0] = PlanarStock::rectangle(WIDTH2, 80.0);
    let mapping = ProblemMapping::identity(1, 2);
    let next = Model::compile(input.clone(), Some((&first, &mapping))).unwrap();
    assert!(!Arc::ptr_eq(&first.stock[0], &next.stock[0]));
    assert!(Arc::ptr_eq(&first.stock[1], &next.stock[1]));
    assert!(Arc::ptr_eq(&first.parts[0].base, &next.parts[0].base));
    assert!(Arc::ptr_eq(&first.parts[0].rings, &next.parts[0].rings));
    assert_eq!(next.parts[0].orientations[0].len(), ORIENTATIONS);
    for (index, orientation) in next.parts[0].orientations[0].iter().enumerate() {
        assert!(Arc::ptr_eq(orientation, &first.parts[0].orientations[0][index]));
        assert!(Arc::ptr_eq(orientation, &next.parts[0].orientations[1][index]));
    }
    let mut reordered = input.clone();
    reordered.stock.swap(0, 1);
    reordered.stock[0].cost += 1.0;
    let swapped = ProblemMapping { stock: vec![Some(1), Some(0)], ..mapping.clone() };
    let mapped = Model::compile(reordered.clone(), Some((&next, &swapped))).unwrap();
    assert!(Arc::ptr_eq(&next.stock[0], &mapped.stock[1]));
    assert!(Arc::ptr_eq(&next.stock[1], &mapped.stock[0]));
    let shared = Arc::new(Model::new(input.clone()).unwrap());
    let mut shared_preparation = ModelPreparation::with_shared_previous(reordered.clone(), Arc::clone(&shared), &swapped).unwrap();
    for _ in 0..3 { assert!(shared_preparation.advance(&mut || true).unwrap().is_none()); }
    let shared_result = shared_preparation.advance(&mut || true).unwrap().unwrap();
    assert!(Arc::ptr_eq(&shared.stock[0], &shared_result.stock[1]));
    assert!(Arc::ptr_eq(&shared.stock[1], &shared_result.stock[0]));
    assert!(Arc::ptr_eq(&shared.parts[0].base, &shared_result.parts[0].base));
    assert!(Arc::ptr_eq(&shared.parts[0].orientations[0][0], &shared_result.parts[0].orientations[1][0]));

    let pose = PlanarPose { x: PIN_X, y: PIN_Y, ..PlanarPose::default() };
    let pin = PlanarPlacement { instance: InstanceId::new(0, 0), stock: StockId::new(0, 0), pose, hold: Hold::Pinned };
    let mut retained = PlanarNester::new(input.clone(), &[pin], 1).unwrap();
    let mut batch = PlanarNester::new(input.clone(), &[pin], 1).unwrap();
    let mut preparation = retained.prepare_replacement(reordered.clone(), swapped.clone()).unwrap();
    let unchanged = retained.encode();
    for _ in 0..3 {
        assert!(preparation.advance(&mut || true).unwrap().is_none());
        assert_eq!(retained.encode(), unchanged);
    }
    let moved = PlanarPose { x: pose.x + 1.0, ..pose };
    let edit = Amendment::Drop { instance: pin.instance, stock: pin.stock, pose: moved, pin: true };
    retained.amend(edit).unwrap();
    batch.amend(edit).unwrap();
    let prepared = preparation.advance(&mut || true).unwrap().unwrap();
    assert!(preparation.advance(&mut || true).unwrap().is_none());
    retained.apply_prepared_replacement(prepared).unwrap();
    batch.replace_problem(reordered.clone(), swapped.clone()).unwrap();
    assert_eq!(retained.best(), batch.best());
    assert_eq!(retained.encode(), batch.encode());
    assert!(retained.best().placements.iter().any(|p| p.instance == pin.instance && p.stock == StockId::new(1, 0) && p.pose == moved && p.hold == Hold::Pinned));
    let mut world_run = PlanarNester::new(input.clone(), &[pin], 1).unwrap();
    let mut world_batch = PlanarNester::new(input.clone(), &[pin], 1).unwrap();
    let mut geometry = world_run.prepare_replacement(reordered.clone(), swapped.clone()).unwrap();
    let prepared = geometry.advance(&mut || false).unwrap().unwrap();
    let mut world = prepared.prepare_world();
    let zero = world.advance(0); assert_eq!(zero.0, 0); assert!(zero.1.is_none());
    let before_world = world_run.encode();
    for _ in 0..2 { let (spent, ready) = world.advance(1); assert_eq!(spent, 1); assert!(ready.is_none()); assert_eq!(world_run.encode(), before_world); }
    world_run.amend(edit).unwrap();
    world_batch.amend(edit).unwrap();
    let ready = loop { let (spent, ready) = world.advance(1); assert_eq!(spent, 1); if let Some(ready) = ready { break ready; } };
    world_run.apply_world_prepared_replacement(ready).unwrap();
    assert!(world.advance(1).1.is_none());
    world_batch.replace_problem(reordered.clone(), swapped.clone()).unwrap();
    assert_eq!(world_run.best(), world_batch.best());
    assert_eq!(world_run.encode(), world_batch.encode());
    assert!(world_run.best().placements.iter().any(|p| p.instance == pin.instance && p.stock == StockId::new(1, 0) && p.pose == moved && p.hold == Hold::Pinned));
    let mut multi = input.clone();
    multi.parts[0].quantity = 4;
    multi.parts[0].value = 3.0;
    multi.parts.push(PlanarPart { outline: Contour::rectangle(3.0, 20.0), quantity: 2, priority: 2, value: 7.0, ..Default::default() });
    multi.rules.objective = Objective::MaximiseValue;
    let mut target = multi.clone(); target.parts[0].quantity = 5; target.stock.swap(0, 1);
    let multi_mapping = ProblemMapping { parts: vec![Some(0), Some(1)], stock: vec![Some(1), Some(0)] };
    let mut warm = vec![pin];
    warm.push(PlanarPlacement { instance: InstanceId::new(1, 0), stock: pin.stock, pose: PlanarPose { x: 30.0, y: 30.0, ..pose }, hold: Hold::Free });
    let invalid_pose = PlanarPlacement { instance: InstanceId::new(1, 0), pose: PlanarPose { x: f64::NAN, ..pose }, ..pin };
    let refusal = NestRefusal::InvalidPose(invalid_pose.instance);
    assert_eq!(PlanarNester::new(multi.clone(), &[pin, invalid_pose], 13).err(), Some(refusal.clone()));
    let mut invalid_initial = PlanarNester::prepare(multi.clone(), vec![pin, invalid_pose].into_iter(), 13).unwrap();
    loop { match invalid_initial.advance(&mut || true) { Ok(None) => {}, Err(error) => { assert_eq!(error, refusal); break; }, Ok(Some(_)) => panic!("invalid warm pose accepted") } }
    assert!(invalid_initial.advance(&mut || true).unwrap().is_none());
    let mut retirement = invalid_initial.into_world_retirement();
    assert_eq!(retirement.advance_solver_model(1), (0, SolverModelRetirementStatus::WorldsPending));
    assert_eq!(retirement.advance(0), (0, false));
    loop { let (spent, done) = retirement.advance(3); assert!(spent <= 3); if done { break; } assert!(spent > 0); }
    loop { let (spent, status) = retirement.advance_solver_model(3); assert!(spent <= 3); if status == SolverModelRetirementStatus::Complete { break; } assert_eq!(status, SolverModelRetirementStatus::Working); assert!(spent > 0); }
    let batch_initial = PlanarNester::new(multi.clone(), &warm, 13).unwrap();
    let mut saw_worlds = false;
    let mut saw_auditor_geometry = false;
    let mut warm_cuts = [false; 2];
    let mut completed = false;
    for cut in 0..100 {
        let rows_seen = std::rc::Rc::new(std::cell::Cell::new(0));
        let observed = rows_seen.clone();
        let rows = warm.clone().into_iter().inspect(move |_| observed.set(observed.get() + 1));
        let mut initial = PlanarNester::prepare(multi.clone(), rows, 13).unwrap();
        let mut result = None;
        for _ in 0..cut { if let Some(done) = initial.advance(&mut || true).unwrap() { result = Some(done); break; } }
        if let Some(done) = result { assert_eq!(done.encode(), batch_initial.encode()); completed = true; break; }
        let rows_seen = rows_seen.get();
        if rows_seen > 0 { warm_cuts[rows_seen - 1] = true; }
        let mut retirement = initial.into_world_retirement();
        let status = retirement.advance_solver_model(0).1;
        if rows_seen > 0 { assert_eq!(status, SolverModelRetirementStatus::WorldsPending); }
        saw_worlds |= status == SolverModelRetirementStatus::WorldsPending;
        let mut retired = 0;
        loop { let (spent, done) = retirement.advance(3); assert!(spent <= 3); retired += spent; if done { break; } assert!(spent > 0); }
        saw_auditor_geometry |= retired > 12;
        if rows_seen > 0 { assert!(retired > 12); }
        while !retirement.advance_partial_model(3).1 {}
        loop { let (spent, status) = retirement.advance_solver_model(3); assert!(spent <= 3); match status { SolverModelRetirementStatus::Complete | SolverModelRetirementStatus::Absent => break, SolverModelRetirementStatus::Working => assert!(spent > 0), other => panic!("unexpected retirement status: {other:?}") } }
    }
    assert!(saw_worlds && saw_auditor_geometry && completed && warm_cuts.into_iter().all(|seen| seen));
    for cut in 0..=REPLAY_UNITS {
        let live = PlanarNester::new(multi.clone(), &[pin], 13).unwrap();
        let before = live.encode();
        let mut geometry = live.prepare_replacement(target.clone(), multi_mapping.clone()).unwrap();
        let mut world = geometry.advance(&mut || false).unwrap().unwrap().prepare_world();
        let prepared = world.advance(usize::MAX).1.unwrap();
        let mut replay = live.prepare_world_replay(prepared).ok().unwrap();
        assert_eq!(replay.advance(0), (0, false));
        assert_eq!(replay.advance(cut), (cut, cut == REPLAY_UNITS));
        let (original, mut partial) = replay.cancel();
        assert_eq!(original.encode(), before);
        loop { let (spent, done) = partial.advance(3); assert!(spent <= 3); if done { break; } assert!(spent > 0); }
        loop { let (spent, status) = partial.advance_model(3); assert!(spent <= 3); if status == SolverModelRetirementStatus::Complete { break; } assert_eq!(status, SolverModelRetirementStatus::Working); assert!(spent > 0); }
    }
    for budget in [1, 2, 7] {
        let live = PlanarNester::new(multi.clone(), &[pin], 13).unwrap();
        let mut batch = PlanarNester::new(multi.clone(), &[pin], 13).unwrap();
        let mut geometry = live.prepare_replacement(target.clone(), multi_mapping.clone()).unwrap();
        let mut world = geometry.advance(&mut || false).unwrap().unwrap().prepare_world();
        let mut replay = live.prepare_world_replay(world.advance(usize::MAX).1.unwrap()).ok().unwrap();
        let mut units = 0;
        loop { let (spent, done) = replay.advance(budget); assert!(spent <= budget); units += spent; if done { break; } assert!(spent > 0); }
        assert_eq!(units, REPLAY_UNITS);
        let (mut live, mut retired) = replay.finish();
        while !retired.advance(3).1 {}
        batch.replace_problem(target.clone(), multi_mapping.clone()).unwrap();
        assert_eq!(live.encode(), batch.encode());
        for _ in 0..10 { assert_eq!(live.step(&mut || true), batch.step(&mut || true)); assert_eq!(live.encode(), batch.encode()); }
    }
    let mut saw_replacement_auditor = false;
    let mut completed_replacement = false;
    for cut in 0..200 {
        let live = PlanarNester::new(multi.clone(), &[pin], 13).unwrap();
        let before = live.encode();
        let mut geometry = live.prepare_replacement(target.clone(), multi_mapping.clone()).unwrap();
        let mut world = geometry.advance(&mut || false).unwrap().unwrap().prepare_world();
        let (spent, ready) = world.advance(cut);
        assert!(spent <= cut);
        let complete = ready.is_some();
        if !complete { assert_eq!(spent, cut); }
        let mut retirement = match ready { Some(ready) => ready.into_retirement(), None => world.into_retirement() };
        let expected = if complete { 7 } else { 2 * cut.min(7) };
        if expected > 0 { assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::WorldsPending)); }
        assert_eq!(retirement.advance(0), (0, expected == 0));
        let mut released = 0;
        loop { let (spent, done) = retirement.advance(3); assert!(spent <= 3); released += spent; if done { break; } assert!(spent > 0); }
        assert!(released >= expected);
        saw_replacement_auditor |= released > expected;
        loop { let (spent, status) = retirement.advance_model(3); assert!(spent <= 3); if status == SolverModelRetirementStatus::Complete { break; } assert_eq!(status, SolverModelRetirementStatus::Working); assert!(spent > 0); }
        assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::Complete));
        assert_eq!(live.encode(), before);
        if complete { completed_replacement = true; break; }
    }
    assert!(saw_replacement_auditor && completed_replacement);
    let mut expected_world_units = None;
    for budget in [1, 2, 7] {
        let mut live = PlanarNester::new(multi.clone(), &[pin], 13).unwrap();
        let mut batch = PlanarNester::new(multi.clone(), &[pin], 13).unwrap();
        live.set_threads(1); batch.set_threads(1);
        let mut geometry = live.prepare_replacement(target.clone(), multi_mapping.clone()).unwrap();
        let mut world = geometry.advance(&mut || false).unwrap().unwrap().prepare_world();
        let (first, partial) = world.advance(1); assert_eq!(first, 1); assert!(partial.is_none());
        live.amend(edit).unwrap(); batch.amend(edit).unwrap();
        let mut units = first;
        let ready = loop { let (spent, ready) = world.advance(budget); assert!(spent <= budget); units += spent; if let Some(ready) = ready { break ready; } assert!(spent > 0); };
        assert!(units > 10);
        assert_eq!(*expected_world_units.get_or_insert(units), units);
        live.apply_world_prepared_replacement(ready).unwrap();
        batch.replace_problem(target.clone(), multi_mapping.clone()).unwrap();
        assert_eq!(live.encode(), batch.encode());
        for _ in 0..10 { assert_eq!(live.step(&mut || true), batch.step(&mut || true)); assert_eq!(live.encode(), batch.encode()); }
    }
    let mut stale_world = PlanarNester::new(input.clone(), &[pin], 1).unwrap();
    let mut geometry = stale_world.prepare_replacement(reordered.clone(), swapped.clone()).unwrap();
    let mut world = geometry.advance(&mut || false).unwrap().unwrap().prepare_world();
    let ready = world.advance(usize::MAX).1.unwrap();
    stale_world.replace_problem(input.clone(), mapping.clone()).unwrap();
    let before_stale_world = stale_world.encode();
    let unused_world = stale_world.apply_world_prepared_replacement(ready).err().unwrap().into_prepared();
    assert_eq!(stale_world.encode(), before_stale_world);
    drop(unused_world);
    let mut stale = PlanarNester::new(input.clone(), &[pin], 1).unwrap();
    let mut pending = stale.prepare_replacement(reordered.clone(), swapped.clone()).unwrap();
    let ready = pending.advance(&mut || false).unwrap().unwrap();
    stale.replace_problem(input.clone(), mapping.clone()).unwrap();
    let before_stale = stale.encode();
    let error = stale.apply_prepared_replacement(ready).err().unwrap();
    let mut unused = error.into_prepared().into_retirement();
    assert_eq!(stale.encode(), before_stale);
    assert_eq!(unused.advance(0), (0, false));
    while !unused.advance(3).1 {}
    assert_eq!(unused.advance(1), (0, true));
    assert_eq!(stale.encode(), before_stale);
    for cut in 0..=3 {
        let mut partial = stale.prepare_replacement(reordered.clone(), swapped.clone()).unwrap();
        for _ in 0..cut { assert!(partial.advance(&mut || true).unwrap().is_none()); }
        let mut retirement = partial.into_retirement();
        loop { let (spent, done) = retirement.advance(3); assert!(spent <= 3); if done { break; } assert!(spent > 0); }
        assert_eq!(retirement.advance(1), (0, true));
        assert_eq!(stale.encode(), before_stale);
    }
    let mut invalid = reordered.clone(); invalid.stock[0].cost = -1.0;
    let mut refused = stale.prepare_replacement(invalid, swapped.clone()).unwrap();
    assert_eq!(refused.advance(&mut || false).err(), Some(NestRefusal::InvalidStock { stock: 0, reason: "margins-cost" }));
    assert_eq!(stale.encode(), before_stale);
    let mut run = PlanarNester::new(input.clone(), &[pin], 1).unwrap();
    run.replace_problem(reordered.clone(), swapped).unwrap();
    let remapped = PlanarPlacement { stock: StockId::new(1, 0), ..pin };
    assert_eq!(run.best().placements, vec![remapped]);
    assert!(verify(&reordered, &[remapped]).is_empty());
    reordered.stock[0].cost = -1.0;
    assert!(run.replace_problem(reordered, mapping.clone()).is_err());
    assert_eq!(run.best().placements, vec![remapped]);

    input.parts[0].allowed_stock = Some(vec![1]);
    let restricted = Model::compile(input.clone(), Some((&next, &mapping))).unwrap();
    assert!(Arc::ptr_eq(&next.parts[0].base, &restricted.parts[0].base));
    assert!(restricted.parts[0].orientations[0].is_empty());
    input.rules.tolerance *= 2.0;
    let changed = Model::compile(input, Some((&next, &mapping))).unwrap();
    assert!(!Arc::ptr_eq(&next.parts[0].base, &changed.parts[0].base));

    let contour = Contour { start: [0.0, 0.0], edges: vec![Edge::Arc { to: [100.0, 0.0], bulge: -1.0 }] };
    let (ring, _) = flatten(&contour, 0.1);
    assert!(ring[1][1] > 0.0);
    for edge in [
        Edge::Quadratic { control: [50000000.0, 50000000.0], to: [100000000.0, 0.0] },
        Edge::Cubic { first: [25000000.0, 50000000.0], second: [75000000.0, 50000000.0], to: [100000000.0, 0.0] },
    ] {
        let input = PlanarProblem {
            parts: vec![PlanarPart { outline: Contour { start: [0.0, 0.0], edges: vec![edge] }, quantity: 1, ..PlanarPart::default() }],
            stock: vec![PlanarStock::rectangle(100.0, 100.0)],
            rules: PlanarRules { tolerance: 0.1, ..PlanarRules::default() },
        };
        assert_eq!(PlanarNester::new(input, &[], 0).err(), Some(NestRefusal::InvalidPart { part: 0, reason: "curve-tolerance-budget" }));
    }
}
""".replace('VECTORS', vectors)
    for symbol, value in {
        'EMPTY_RETIRE_UNITS': empty_retire_units,
        'PENDING_ORDER': pending_order,
        'CHECKPOINT_BYTES': checkpoint_bytes,
        'REPLAY_UNITS': replay_units,
        'ANGLE_STEP': reuse['angleStepDegrees'],
        'WIDTH0': reuse['stockWidths'][0],
        'WIDTH1': reuse['stockWidths'][1],
        'WIDTH2': reuse['replacementWidth'],
        'ORIENTATIONS': reuse['expectedOrientations'],
        'PIN_X': reuse['pinPose'][0],
        'PIN_Y': reuse['pinPose'][1],
    }.items():
        program = program.replace(symbol, str(value))
    source = path / 'test.rs'
    source.write_text(program)
    executable = path / 'test'
    dependencies = [arg for name, library in crates.items() for arg in ('--extern', f'{name}={library}')]
    subprocess.run(rustc + [str(source), *dependencies, '-o', str(executable)], check=True)
    subprocess.run([executable], check=True)

print('Passed SQLite sagitta oracle and native plan compilation with real Nest crates.')
