from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture = json.loads((plugin / '🧪️tests/🧫️fixtures/spatial-rebind-work.json').read_text())
origin = next(path for path in (plugin / '🗿️artifacts/🧊️3d').rglob("🦀️.rs") if path.parent.name == "🧠️session" and "🪺️nest" in str(path))
rebind = re.search(r'    fn replace_problem\(&mut self, next: Arc<Nest3dSnapshot>.*?\n    \}', origin.read_text(), re.S)[0]
driver = '''
use std::{cell::Cell, collections::BTreeSet, sync::Arc};
thread_local! { static COMPILES: Cell<u32> = const { Cell::new(0) }; }
type Rows = Vec<u32>;
struct Rules { seed: u64 }
struct Nest3dSnapshot { rules: Rules }
struct Problem;
struct Engine;
impl Engine {
    fn replace_problem(&mut self, _: u32, _: &u32) -> Result<(), Refusal> { Ok(()) }
}
impl Problem {
    fn problem(&self) -> &u32 { &0 }
    fn mapping(&self, _: &Problem) -> u32 { 0 }
}
struct Refusal;
impl Refusal { fn id(&self) -> &'static str { "refused" } }
fn compile_problem(_: &Nest3dSnapshot, _: Option<&()>) -> Result<Problem, Refusal> {
    COMPILES.with(|count| count.set(count.get() + 1));
    Ok(Problem)
}
struct Session {
    base: Arc<Nest3dSnapshot>, preparation: Option<()>, problem: Option<Problem>,
    nester: Option<Engine>, children: Option<()>, excluded: BTreeSet<u32>,
    mesh_refusal: Option<()>, refusal: Option<&'static str>, warm: Cell<u32>,
    fallback: u32, restored_holds: u32,
}
impl Session {
    fn best_so_far(&self) -> Rows {
        self.warm.set(self.warm.get() + 1);
        vec![42]
    }
    fn exists(&self, _: &u32) -> bool { true }
    fn prune_held(&mut self) {}
    fn rebuild(&mut self, rows: Rows) {
        assert_eq!(rows, vec![42]);
        assert!(compile_problem(&self.base, self.children.as_ref()).is_ok());
        self.fallback += 1;
    }
    fn restate_holds(&mut self) { self.restored_holds += 1; }
METHOD
}
fn main() {
    let a: Vec<_> = std::env::args().skip(1).map(|s| s.parse::<u64>().unwrap()).collect();
    let mut session = Session {
        base: Arc::new(Nest3dSnapshot { rules: Rules { seed: a[0] } }),
        preparation: (a[2] == 1).then_some(()),
        problem: (a[3] == 1).then_some(Problem), nester: (a[3] == 1).then_some(Engine),
        children: None, excluded: BTreeSet::new(), mesh_refusal: None, refusal: None,
        warm: Cell::new(0), fallback: 0, restored_holds: 0,
    };
    session.replace_problem(Arc::new(Nest3dSnapshot { rules: Rules { seed: a[1] } }), a[4] == 1);
    assert_eq!(session.base.rules.seed, a[1]);
    println!("[{},{},{},{}]", COMPILES.with(Cell::get), session.warm.get(), session.fallback, session.restored_holds);
}
'''.replace('METHOD', rebind)
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    source = Path(scratch) / 'probe.rs'
    binary = Path(scratch) / 'probe'
    source.write_text(driver)
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source), '-o', str(binary)], check=True)
    for case in fixture:
        args = case['input']
        compiled, warm, fallback, retained = oracle.execute('''
            with routing(old_seed, new_seed, preparing, engine, deferred) as (values (?, ?, ?, ?, ?)),
            branch as (select not preparing and engine and old_seed = new_seed as retain, preparing and deferred as await from routing)
            select not await, not retain and not await, not retain and not await, retain from branch
        ''', args).fetchone()
        actual = subprocess.check_output([str(binary), *map(str, args)], text=True)
        assert json.loads(actual) == case['work'] == [compiled, warm, fallback, retained], (case, actual)
print('Spatial session replacement uses the minimum warm capture and compilation across five routes')
