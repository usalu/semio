from pathlib import Path
import json
import re
import subprocess
import tempfile

schema = next(Path.cwd().glob('✏️s/*/🪺️nest/*/🧊️3d/*/*/*/*/🧬️schema'))
fixture = json.loads((schema.parent / '🧪️tests/🧫️fixtures/rule-field-concurrency.json').read_text())
snapshot = (schema / '📸️snapshot/🦀️.rs').read_text()
rules = (schema / '🔺️diff/⚙️rules/🦀️.rs').read_text()

def declaration(source, name):
    return re.search(r'^(?:pub )?' + name + r'\b.*?^\}', source, re.M | re.S).group(0)

def plain(source):
    return '\n'.join(line for line in source.splitlines() if not line.lstrip().startswith(('#[value', '#[canonical_json', '//!', 'use ')))

definitions = '\n'.join([
    '#[derive(Clone, Copy, Debug, Default, PartialEq)]', declaration(snapshot, 'enum Objective3d'),
    '#[derive(Clone, Copy, Debug, Default, PartialEq)]', declaration(snapshot, 'struct Balance'),
    '#[derive(Clone, Debug, PartialEq)]', plain(declaration(snapshot, 'struct Rules3d')),
    declaration(snapshot, 'impl Default for Rules3d'), declaration(snapshot, 'impl Rules3d'),
    '#[derive(Clone, Copy, Debug, PartialEq)]', declaration(rules, 'enum Rules3dEdit'),
    declaration(rules, 'impl Rules3dEdit'),
    '#[derive(Clone, Debug, Default, PartialEq)]', declaration(rules, 'struct Rules3dPatch'),
    declaration(rules, 'impl Rules3dPatch'),
])
program = r'''
mod protocol {
    #[derive(Debug)]
    pub struct MutationApplyError;
    impl MutationApplyError { pub fn new(_: impl Into<String>, _: impl Into<String>) -> Self { Self } }
}
fn non_negative(values: &[f64]) -> bool { values.iter().all(|value| value.is_finite() && *value >= 0.0) }
DEFINITIONS

fn main() {
    let base = Rules3d { seed: SEED0, objective: Objective3d::OBJECTIVE0, work_limit: Some(LIMIT),
        balance: Some(Balance { max_offset_x: X0, max_offset_y: Y0 }), ..Rules3d::default() };
    let next = Rules3d { seed: SEED1, objective: Objective3d::OBJECTIVE1,
        balance: Some(Balance { max_offset_x: X1, max_offset_y: Y1 }), ..base.clone() };
    for (first, second) in [("seed", "objective"), ("balanceX", "balanceY")] {
        let first = Rules3dEdit::for_field(&base, &next, first).unwrap();
        let second = Rules3dEdit::for_field(&base, &next, second).unwrap();
        let forward = Rules3dPatch { edits: vec![first, second] };
        let reversed = Rules3dPatch { edits: vec![second, first] };
        let both = forward.apply(&base).unwrap();
        assert_eq!(both, reversed.apply(&base).unwrap());
        assert_eq!(forward.inverse().apply(&both).unwrap(), base);
        assert!(forward.apply(&both).is_err());
    }
    let full = Rules3dPatch::between(&base, &next).unwrap();
    assert_eq!(full.apply(&base).unwrap(), next);
    assert_eq!(full.inverse().apply(&next).unwrap(), base);
    let absent = Rules3d { balance: None, work_limit: None, ..base.clone() };
    let disable = Rules3dPatch::between(&base, &absent).unwrap();
    assert_eq!(disable.apply(&base).unwrap(), absent);
    assert!(disable.apply(&next).is_err());
    let enable = disable.inverse();
    assert_eq!(enable.apply(&absent).unwrap(), base);
    let subset = Rules3d { objective: Objective3d::SubsetSum, target_volume: Some(40.0), ..base.clone() };
    let choose = Rules3dPatch::between(&base, &subset).unwrap();
    assert_eq!(choose.apply(&base).unwrap(), subset);
    assert_eq!(choose.inverse().apply(&subset).unwrap(), base);
    let invalid = Rules3dPatch { edits: vec![Rules3dEdit::TargetVolume { expected: Some(40.0), replacement: None }] };
    assert!(invalid.apply(&subset).is_err());
}
'''
for symbol, value in {
    'DEFINITIONS': definitions, 'SEED0': fixture['seed']['expected'], 'SEED1': fixture['seed']['replacement'],
    'OBJECTIVE0': fixture['objective']['expected'], 'OBJECTIVE1': fixture['objective']['replacement'],
    'LIMIT': fixture['workLimit']['expected'],
    'X0': float(fixture['balanceX']['expected']), 'X1': float(fixture['balanceX']['replacement']),
    'Y0': float(fixture['balanceY']['expected']), 'Y1': float(fixture['balanceY']['replacement']),
}.items():
    program = program.replace(symbol, str(value))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = Path(scratch)
    code = path / 'test.rs'
    code.write_text(program)
    executable = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', '-Awarnings', str(code), '-o', str(executable)], check=True)
    subprocess.run([executable], check=True)
print('Passed native rule guards, independent axes, inverse and Subset Sum rule composition.')
