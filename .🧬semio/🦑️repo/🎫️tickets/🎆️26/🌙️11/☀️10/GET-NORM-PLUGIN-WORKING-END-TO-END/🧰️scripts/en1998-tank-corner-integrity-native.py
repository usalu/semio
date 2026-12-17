from pathlib import Path
import json
import subprocess
import sys
import tempfile
import tomllib

root = Path(sys.argv[1])
catalogue = root / '🧬️schema' / '📐️formulas' / '📇️catalogue'
evaluators = catalogue / '🧮️evaluators'
vectors = json.loads((root / '🧪️tests' / '🧫️fixtures' / 'tank-corner-integrity.json').read_text())
driver = r'''
#[derive(Clone, Copy, PartialEq, Debug)] enum CheckStatus { Pass, Fail, UnverifiedBasis }
struct LocalizedCopy(String, String);
impl LocalizedCopy { fn new(en: impl Into<String>, de: impl Into<String>) -> Self { Self(en.into(), de.into()) } }
pub struct Row {
    key: &'static str,
    explanation: LocalizedCopy,
    status: CheckStatus,
}
impl Row {
    fn evidence(key: &'static str, _: &'static str, _: &'static str, status: CheckStatus, explanation: LocalizedCopy) -> Self {
        Self { key, explanation, status }
    }
}
pub struct Inputs<'a>([&'a str; 6]);
impl Inputs<'_> {
    fn t(&self, key: &str) -> Result<&str, String> {
        let keys = ["anchorage", "location", "analysis", "criteria", "stress", "strain"];
        keys.into_iter().zip(self.0).find(|(candidate, _)| key.strip_prefix("tank_corner_") == Some(*candidate))
            .map(|(_, value)| value).ok_or_else(String::new)
    }
}
type Outcome = Result<Vec<Row>, String>;
fn probe(name: &str, values: [&str; 6], expected: CheckStatus, source_in_report: bool) {
    let result = tank_corner_integrity(&Inputs(values)).unwrap();
    assert_eq!(result.len(), 1);
    let [row] = result.as_slice() else { unreachable!() };
    assert_eq!(row.key, "corner-integrity");
    assert_eq!(row.status, expected, "{name}");
    assert_ne!(row.explanation.0, row.explanation.1, "{name}");
    if source_in_report {
        for explanation in [&row.explanation.0, &row.explanation.1] {
            for source in &values[1..4] {
                assert!(explanation.contains(source), "{name}: {source}");
            }
        }
    }
}
'''
quote = lambda value: json.dumps(value, ensure_ascii=False)
implementation = (evaluators / '🦀️.rs').read_text()
function = 'pub fn tank_corner_integrity(' + implementation.split('pub fn tank_corner_integrity(', 1)[1]
delimiter = function.find('\n}', function.find('Ok(vec![')) + 2
assert delimiter > 1
driver += '#[path = ' + quote(str((evaluators / 'tank-corner-integrity.rs').resolve())) + ']\nmod tank_corner_integrity;\n'
driver += function[:delimiter] + '\nfn main() {\n'
statuses = {'pass': 'Pass', 'fail': 'Fail', 'unverified': 'UnverifiedBasis'}
keys = ('anchorage', 'location', 'analysis', 'criteria', 'stress', 'strain')
for row in vectors:
    inputs = ', '.join(quote(row[key]) for key in keys)
    has_source = str(row['anchorage'] in ('anchored', 'unanchored') and all(row[key].strip() for key in keys[1:4])).lower()
    driver += f"    probe({quote(row['name'])}, [{inputs}], CheckStatus::{statuses[row['status']]}, {has_source});\n"
driver += '}\n'
toolchain = tomllib.loads(Path('rust-toolchain.toml').read_text())['toolchain']['channel']
generated = Path(__file__).parent.parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / 'corner.rs'
    target = Path(work) / ('corner.exe' if sys.platform == 'win32' else 'corner')
    source.write_text(driver)
    compiler = ['repo', 'tools', 'exec', '--light', 'rustup', '--', 'run', toolchain, 'rustc', '--edition=2024']
    subprocess.run([*compiler, str(source), '-o', str(target)], check=True)
    subprocess.run([str(target.resolve())], check=True)
    for path in (catalogue / '🦀️.rs', catalogue / '📚️inputs' / '🦀️.rs', catalogue / '🧪️tests' / '🔬️unit' / '🦀️.rs'):
        subprocess.run([*compiler, '-Z', 'parse-crate-root-only', str(path)], check=True)
print(f'Actual Annex A.10.1 decision and report passed {len(vectors)} fixture cases')
