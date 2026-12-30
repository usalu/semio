from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
fixture = json.loads((ticket / 'dsl-projection-work.json').read_text())
module = Path('🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/⏱️projection-work/🦀️.rs').resolve()
with sqlite3.connect(':memory:') as oracle:
    calculations = {
        'ordinal': 'select (1 + :index) * :cost',
        'sequence': 'select :cost + 1',
        'sequence-key': 'select :cost + (:index + 1) * 3',
        'maximum': 'select max(work) from (select NULL work union all select 2 union all select 4)',
    }
    for case in fixture:
        if case['path'] in calculations:
            assert str(oracle.execute(calculations[case['path']], case).fetchone()[0]) == case['expected']

scratch = ticket / '🗑️generated'
scratch.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=scratch) as directory:
    work = Path(directory)
    source = work / 'check.rs'
    source.write_text(f'#[path = "{module.as_posix()}"]\nmod bounds;\n' + r'''
extern crate self as semio_framework_value;
#[derive(Clone, Copy, PartialEq, Eq)]
enum ValueRefusalKind { WorkLimit, UnsupportedOwner, InvariantViolated }
#[derive(Clone, PartialEq, Eq)]
struct ValueError(ValueRefusalKind, &'static str);
impl ValueError {
    fn literal(kind: ValueRefusalKind, message: &'static str) -> Self { Self(kind, message) }
}
fn projection_path_error() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, "retained field projection source path changed")
}
trait DslField {
    fn projection_work_bound(path: &[usize]) -> Result<u64, ValueError>;
    fn projection_key_work_bound(path: &[usize], index: usize) -> Result<u64, ValueError>;
}
struct Child;
impl DslField for Child {
    fn projection_work_bound(path: &[usize]) -> Result<u64, ValueError> {
        bounds::leaf_projection_work_bound(path)
    }
    fn projection_key_work_bound(path: &[usize], index: usize) -> Result<u64, ValueError> {
        if !path.is_empty() { return Err(projection_path_error()); }
        bounds::ordinal_projection_work_bound(index, 3)
    }
}
fn main() {
    use bounds::*;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let index = || args[1].parse().unwrap();
    let cost = || args[2].parse().unwrap();
    let result = match args[0].as_str() {
        "leaf" => leaf_projection_work_bound(&[]),
        "missing-leaf" => leaf_projection_work_bound(&[0]),
        "ordinal" => ordinal_projection_work_bound(index(), cost()),
        "sequence" => sequence_projection_work_bound::<Child>(&[index()], cost()),
        "sequence-key" => sequence_key_work_bound::<Child>(&[0], index(), cost()),
        "missing-sequence-key" => sequence_key_work_bound::<Child>(&[], 0, 3),
        "maximum" => maximum_projection_work_bound([Ok(2), Err(projection_path_error()), Ok(4)]),
        "missing-maximum" => maximum_projection_work_bound([Err(projection_path_error())]),
        "unknown-maximum" => maximum_projection_work_bound([
            Ok(4), Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "unknown owner"))
        ]),
        "sum-overflow" => add_projection_work_bound(u64::MAX, Ok(1)),
        "ordinal-overflow" => ordinal_projection_work_bound(1, u64::MAX),
        case => panic!("unknown case {case}"),
    };
    match result {
        Ok(work) => print!("{work}"),
        Err(error) if error == projection_path_error() => print!("missing"),
        Err(ValueError(ValueRefusalKind::WorkLimit, _)) => print!("overflow"),
        Err(ValueError(ValueRefusalKind::UnsupportedOwner, _)) => print!("unsupported"),
        Err(_) => panic!("unexpected refusal"),
    }
}
''')
    binary = work / 'check'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source), '-o', str(binary)], check=True)
    for case in fixture:
        actual = subprocess.check_output(
            [str(binary), case['path'], str(case.get('index', 0)), str(case.get('cost', 0))], text=True
        )
        assert actual == case['expected'], (case, actual)
print(f'{len(fixture)} projection work cases passed; numeric results agree with SQLite')
