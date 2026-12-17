from pathlib import Path
import json
import subprocess
import sys
import tempfile
import tomllib

root = Path(sys.argv[1])
catalogue = root / '🧬️schema' / '📐️formulas' / '📇️catalogue'
evaluators = catalogue / '🧮️evaluators'
vectors = json.loads((root / '🧪️tests' / '🧫️fixtures' / 'tank-shell-buckling.json').read_text())
driver = r'''
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq, Debug)] enum CheckStatus { Pass, Fail, UnverifiedBasis }
enum QuantityKind { Stress }
struct LocalizedCopy;
impl LocalizedCopy { fn new(_: impl AsRef<str>, _: impl AsRef<str>) -> Self { Self } }
pub struct Row {
    key: &'static str,
    values: Option<(f64, f64)>,
    status: Option<CheckStatus>,
}
impl Row {
    fn new(key: &'static str, _: &'static str, _: &'static str, _: QuantityKind, value: f64, limit: f64, _: String) -> Self {
        Self { key, values: Some((value, limit)), status: None }
    }
    fn evidence(key: &'static str, _: &'static str, _: &'static str, status: CheckStatus, _: LocalizedCopy) -> Self {
        Self { key, values: None, status: Some(status) }
    }
}
pub struct Inputs<'a>(BTreeMap<String, f64>, &'a str, &'a str);
impl Inputs<'_> {
    fn n(&self, key: &str) -> Result<f64, String> { self.0.get(key).copied().ok_or_else(String::new) }
    fn t(&self, key: &str) -> Result<&str, String> {
        match key { "tank_shell_source" => Ok(self.1), "tank_shell_quality" => Ok(self.2), _ => Err(String::new()) }
    }
}
type Outcome = Result<Vec<Row>, String>;
fn probe(name: &str, values: [f64; 8], quality: &str, source: &str, expected: [(CheckStatus, Option<f64>); 2]) {
    let keys = ["radius", "thickness", "modulus", "yield_stress", "min_pressure", "max_pressure", "elastic_demand", "plastic_demand"];
    let result = tank_shell_buckling(&Inputs(keys.into_iter().zip(values).map(|(key, value)| (format!("tank_shell_{key}"), value)).collect(), source, quality)).unwrap();
    assert_eq!(result.len(), 2);
    for ((result, (status, limit)), key) in result.iter().zip(expected).zip(["elastic-buckling", "elastic-plastic-collapse"]) {
        assert_eq!(result.key, key);
        if let Some((computed, actual)) = result.values {
            assert_eq!(if computed <= actual { CheckStatus::Pass } else { CheckStatus::Fail }, status, "{name} {key}");
            assert!((actual - limit.unwrap()).abs() <= 1e-6 * actual.abs().max(1.0), "{name} {key}: {actual:?} != {limit:?}");
        } else {
            assert_eq!(result.status, Some(status), "{name} {key}");
            assert!(limit.is_none() || limit == Some(0.0), "{name} {key}: {limit:?}");
        }
    }
}
'''
implementation = (evaluators / '🦀️.rs').read_text()
function = 'pub fn tank_shell_buckling(' + implementation.split('pub fn tank_shell_buckling(', 1)[1]
delimiter = function.find('\n}', function.find('Ok(vec![')) + 2
assert delimiter > 1
driver += '#[path = ' + json.dumps(str((evaluators.parents[1] / '🛢️tank-shell/🦀️.rs').resolve()), ensure_ascii=False) + ']\nmod tank_shell_buckling;\n'
driver += function[:delimiter] + '\nfn main() {\n'
keys = 'radius thickness modulus yield_stress min_pressure max_pressure elastic_demand plastic_demand'.split()
statuses = {'pass': 'Pass', 'fail': 'Fail', 'unverified': 'UnverifiedBasis'}
for row in vectors:
    values = ', '.join(repr(float(row[key])) for key in keys)
    expected = []
    for mode in ('elastic', 'plastic'):
        limit = row.get(mode + '_limit')
        expected.append(f"(CheckStatus::{statuses[row[mode + '_status']]}, {f'Some({limit!r})' if limit is not None else 'None'})")
    driver += f"    probe({json.dumps(row['name'])}, [{values}], {json.dumps(row['quality'])}, \"Tank T-1\", [{', '.join(expected)}]);\n"
driver += '''    probe("missing source", [10.0, 0.01, 210e9, 235e6, 0.0, 50e3, 30e6, 50e6], "normal", " ", [(CheckStatus::UnverifiedBasis, None); 2]);
    probe("nonfinite shell radius", [f64::INFINITY, 0.01, 210e9, 235e6, 0.0, 50e3, 30e6, 50e6], "normal", "T-1", [(CheckStatus::UnverifiedBasis, None); 2]);
}
'''
toolchain = tomllib.loads(Path('rust-toolchain.toml').read_text())['toolchain']['channel']
generated = Path(__file__).parent.parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / 'buckling.rs'
    target = Path(work) / ('buckling.exe' if sys.platform == 'win32' else 'buckling')
    source.write_text(driver)
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustup', '--', 'run', toolchain, 'rustc', '--edition=2024', str(source), '-o', str(target)], check=True)
    subprocess.run([str(target.resolve())], check=True)
    for path in (catalogue / '🦀️.rs', catalogue / '📚️inputs' / '🦀️.rs', catalogue / '🧪️tests' / '🔬️unit' / '🦀️.rs', root / '🧭️spec-trace' / '🦀️.rs'):
        subprocess.run(['repo', 'tools', 'exec', '--light', 'rustup', '--', 'run', toolchain, 'rustc', '--edition=2024', '-Z', 'parse-crate-root-only', str(path)], check=True)
print(f'Actual evaluator and kernel passed {len(vectors)} vectors and two basis probes, with four native source roots parsed.')
