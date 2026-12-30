from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

engine = next(Path.cwd().glob('✏️s/*/🪺️nest/⚙️engine'))
case = json.loads((engine / '◻️planar/🧪️tests/🎯️behaviour/model-preparation.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    areas = [oracle.execute('select ? * ?', part[:2]).fetchone()[0] for part in case['parts']]
    instances = oracle.execute('select ' + ' + '.join('?' for _ in case['parts']), [p[2] for p in case['parts']]).fetchone()[0]
    assert areas == case['areas'] and instances == case['instances']
    assert len(case['stock']) + len(case['parts']) == case['quanta']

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
        subprocess.run(rustc + features + ['--crate-type', 'rlib', '--crate-name', package, str(engine / folder / '🦀️.rs'), *deps, '-o', str(output)], check=True)
        crates[package] = output
    parts = ','.join(f'part({w}.0, {h}.0, {q})' for w, h, q in case['parts'])
    stock = ','.join(f'PlanarStock::rectangle({w}.0, {h}.0)' for w, h in case['stock'])
    areas = ','.join(f'{a}.0' for a in case['areas'])
    source = path / 'test.rs'
    source.write_text('''use semio_s_plugin_nest_planar::*;
use semio_s_plugin_nest_geometry::compiled::{Model, ModelPreparation};
use std::sync::Arc;
fn main() {
    let part = |w, h, quantity| PlanarPart { outline: Contour::rectangle(w, h), quantity, ..PlanarPart::default() };
    let problem = PlanarProblem { parts: vec![PARTS], stock: vec![STOCK], rules: PlanarRules::default() };
    let previous = Model::new(problem.clone()).unwrap();
    let mapping = ProblemMapping::identity(previous.parts.len(), previous.stock.len());
    let mut preparation = ModelPreparation::new(problem.clone(), Some((&previous, &mapping))).unwrap();
    for _ in 0..QUANTA { assert!(preparation.advance(&mut || true).unwrap().is_none()); }
    let model = preparation.advance(&mut || true).unwrap().unwrap();
    assert_eq!(model.parts.iter().map(|p| p.area).collect::<Vec<_>>(), vec![AREAS]);
    assert_eq!(model.instances.len(), INSTANCES);
    assert!(Arc::ptr_eq(&model.stock[0], &previous.stock[0]));
    assert!(Arc::ptr_eq(&model.parts[0].base, &previous.parts[0].base));
    assert!(Arc::ptr_eq(&model.parts[0].orientations[0][0], &previous.parts[0].orientations[0][0]));
    assert!(preparation.advance(&mut || true).unwrap().is_none());
    let stock_refs = Arc::strong_count(&previous.stock[0]);
    let orientation_refs = Arc::strong_count(&previous.parts[0].orientations[0][0]);
    let mut partial = ModelPreparation::new(problem.clone(), Some((&previous, &mapping))).unwrap();
    for _ in 0..2 { assert!(partial.advance(&mut || true).unwrap().is_none()); }
    assert!(Arc::strong_count(&previous.stock[0]) > stock_refs);
    assert!(Arc::strong_count(&previous.parts[0].orientations[0][0]) > orientation_refs);
    let mut partial = partial.into_retirement();
    assert_eq!(partial.advance(0), (0, false));
    loop {
        let (spent, done) = partial.advance(2);
        assert!(spent <= 2);
        if done { break; }
        assert!(spent > 0);
    }
    assert_eq!(partial.advance(2), (0, true));
    assert_eq!(Arc::strong_count(&previous.stock[0]), stock_refs);
    assert_eq!(Arc::strong_count(&previous.parts[0].orientations[0][0]), orientation_refs);
    assert_eq!(previous.parts[0].area, AREAS_FIRST);
    let mut with_obstacles = problem.clone();
    with_obstacles.stock[0].holes.push(Contour::rectangle(2.0, 2.0));
    with_obstacles.stock[0].defects.push(Contour::rectangle(3.0, 3.0));
    let mut unique = ModelPreparation::new(with_obstacles, None).unwrap();
    assert!(unique.advance(&mut || true).unwrap().is_none());
    let mut unique = unique.into_retirement();
    assert_eq!(unique.advance(3), (3, false));
    while !unique.advance(2).1 {}
    let batch = PlanarNester::new(problem.clone(), &[], 23).unwrap();
    let mut retained = PlanarNester::prepare(problem.clone(), std::iter::empty(), 23).unwrap();
    for _ in 0..QUANTA + 1 { assert!(retained.advance(&mut || true).unwrap().is_none()); }
    let mut world_quanta = 0;
    let ready = loop { world_quanta += 1; if let Some(ready) = retained.advance(&mut || true).unwrap() { break ready; } };
    assert!(world_quanta > INSTANCES);
    assert_eq!(ready.encode(), batch.encode());
    assert!(retained.advance(&mut || true).unwrap().is_none());
    let mut solver = ready;
    for _ in 0..8 { solver.step(&mut || true); }
    let mut retirement = solver.into_world_retirement();
    assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::WorldsPending));
    assert_eq!(retirement.advance(0), (0, false));
    let mut units = 0;
    loop {
        let (spent, done) = retirement.advance(3);
        assert!(spent <= 3);
        units += spent;
        if done { break; }
        assert!(spent > 0);
    }
    assert!(units >= INSTANCES);
    assert_eq!(retirement.advance(1), (0, true));
    assert_eq!(retirement.advance_model(0), (0, SolverModelRetirementStatus::Working));
    loop {
        let (spent, status) = retirement.advance_model(2);
        assert!(spent <= 2);
        if status == SolverModelRetirementStatus::Complete { break; }
        assert_eq!(status, SolverModelRetirementStatus::Working);
        assert!(spent > 0);
    }
    assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::Complete));
    let mut unfinished = PlanarNester::prepare(problem.clone(), std::iter::empty(), 23).unwrap();
    let mut before_world = PlanarNester::prepare(problem.clone(), std::iter::empty(), 23).unwrap().into_world_retirement();
    assert_eq!(before_world.advance(1), (0, true));
    assert_eq!(before_world.advance_solver_model(1), (0, SolverModelRetirementStatus::Absent));
    assert_eq!(before_world.advance_partial_model(0), (0, false));
    while !before_world.advance_partial_model(2).1 {}
    assert_eq!(before_world.advance_partial_model(1), (0, true));
    for _ in 0..QUANTA + 1 { assert!(unfinished.advance(&mut || true).unwrap().is_none()); }
    assert!(unfinished.advance(&mut || true).unwrap().is_none());
    let mut unfinished = unfinished.into_world_retirement();
    assert_eq!(unfinished.advance(0), (0, false));
    while !unfinished.advance(2).1 {}
    assert_eq!(unfinished.advance(1), (0, true));
    while unfinished.advance_solver_model(2).1 != SolverModelRetirementStatus::Complete {}
    assert_eq!(unfinished.advance_solver_model(1), (0, SolverModelRetirementStatus::Complete));
    let mut invalid = problem;
    invalid.parts[1].spacing = -1.0;
    let mut refused = ModelPreparation::new(invalid, None).unwrap();
    assert!(refused.advance(&mut || true).unwrap().is_none());
    assert!(refused.advance(&mut || true).unwrap().is_none());
    assert_eq!(refused.advance(&mut || true).err(), Some(NestRefusal::InvalidPart { part: 1, reason: "spacing-value" }));
}'''.replace('PARTS', parts).replace('STOCK', stock).replace('QUANTA', str(case['quanta'])).replace('AREAS_FIRST', f'{case["areas"][0]}.0').replace('AREAS', areas).replace('INSTANCES', str(case['instances'])))
    executable = path / 'test'
    deps = [arg for name, library in crates.items() for arg in ('--extern', f'{name}={library}')]
    subprocess.run(rustc + [str(source), *deps, '-o', str(executable)], check=True)
    subprocess.run([executable], check=True)
    stub = path / 'serde_stub.rs'
    stub.write_text('''#[derive(Clone, Debug)] pub struct Value;
impl std::ops::Index<&str> for Value { type Output = Value; fn index(&self, _: &str) -> &Value { self } }
impl std::ops::Index<usize> for Value { type Output = Value; fn index(&self, _: usize) -> &Value { self } }
impl Value { pub fn as_f64(&self) -> Option<f64> { None } pub fn as_array(&self) -> Option<&Vec<Value>> { None } }
pub fn from_str<T>(_: &str) -> Result<T, &'static str> { Err("unavailable in this focused test") }
pub fn from_value<T>(_: Value) -> Result<T, &'static str> { Err("unavailable in this focused test") }''')
    stub_library = path / 'libserde_json.rlib'
    subprocess.run(rustc + ['--crate-type', 'rlib', '--crate-name', 'serde_json', str(stub), '-o', str(stub_library)], check=True)
    unit = path / 'planar-unit'
    subprocess.run(rustc + ['--test', '--crate-name', 'semio_s_plugin_nest_planar', str(engine / '◻️planar/🦀️.rs'), *deps, '--extern', f'serde_json={stub_library}', '-o', str(unit)], check=True)
    subprocess.run([unit, '--exact', 'nester::retirement_tests::model_retirement_waits_for_worlds_and_shared_owners'], check=True)
    subprocess.run([unit, '--exact', 'verify::tests::sweep_cursor_preserves_pair_order_for_every_budget'], check=True)
    subprocess.run([unit, '--exact', 'verify::tests::guillotine_cursor_matches_recursive_check_across_budgets'], check=True)
    subprocess.run([unit, '--exact', 'verify::tests::incremental_violation_order_matches_stable_batch_sort'], check=True)
    subprocess.run([unit, '--exact', 'verify::tests::retained_conflicts_match_unindexed_oracle'], check=True)
print('Passed SQLite fixture oracle and real-crate incremental preparation checks.')
