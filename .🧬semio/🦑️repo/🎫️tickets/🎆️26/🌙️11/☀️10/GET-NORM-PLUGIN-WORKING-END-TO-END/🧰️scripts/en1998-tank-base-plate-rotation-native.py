from pathlib import Path
import json
import subprocess
import sys
import tempfile
import tomllib

root = Path(sys.argv[1])
catalogue = root / '🧬️schema' / '📐️formulas' / '📇️catalogue'
evaluators = catalogue / '🧮️evaluators'
vectors = json.loads((root / '🧪️tests' / '🧫️fixtures' / 'tank-base-plate-rotation.json').read_text())
driver = r'''
use tank_base_plate_rotation::{Assessment, Geometry};
fn probe(name: &str, basis: &str, source: &str, inputs: [Option<f64>; 4], capacity_source: &str,
         expected: (&str, Option<f64>, Option<f64>)) {
    let [radius, separation, uplift, capacity] = inputs;
    let geometry = Geometry { radius, separation, uplift };
    match tank_base_plate_rotation::assess(basis, source, geometry, capacity, capacity_source) {
        Assessment::Rotation { demand, capacity, passes } => {
            assert_eq!(if passes {"pass"} else {"fail"}, expected.0, "{name}");
            assert!((demand - expected.1.unwrap()).abs() < 1e-12, "{name}: {demand}");
            assert_eq!(capacity, expected.2.unwrap(), "{name}");
        }
        Assessment::NoUplift => assert_eq!(expected.0, "not-applicable", "{name}"),
        Assessment::Unverified => assert_eq!(expected.0, "unverified", "{name}"),
    }
}
'''
quote = lambda value: json.dumps(value, ensure_ascii=False)
def number(value):
    return 'None' if value is None else f'Some({float(value)!r})'

driver += '#[path = ' + quote(str((evaluators / 'tank-base-plate-rotation.rs').resolve())) + ']\nmod tank_base_plate_rotation;\nfn main() {\n'
for row in vectors:
    inputs = ', '.join(number(row[key]) for key in ('radius', 'separation', 'uplift', 'capacity'))
    expected = f"({quote(row['status'])}, {number(row['demand'])}, {number(row['limit'])})"
    driver += f"    probe({quote(row['name'])}, {quote(row['basis'])}, {quote(row['source'])}, [{inputs}], {quote(row['capacity_source'])}, {expected});\n"
driver += '''    probe("overflowing rotation", "annex-020", "report", [Some(1.0), Some(f64::MIN_POSITIVE), Some(f64::MAX), None], "", ("unverified", None, None));
    probe("nonfinite project capacity", "project", "report", [Some(6.0), Some(4.0), Some(0.48), Some(f64::NAN)], "analysis", ("unverified", None, None));
}
'''
toolchain = tomllib.loads(Path('rust-toolchain.toml').read_text())['toolchain']['channel']
generated = Path(__file__).parent.parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / 'rotation.rs'
    target = Path(work) / ('rotation.exe' if sys.platform == 'win32' else 'rotation')
    source.write_text(driver)
    compiler = ['repo', 'tools', 'exec', '--light', 'rustup', '--', 'run', toolchain, 'rustc', '--edition=2024']
    subprocess.run([*compiler, str(source), '-o', str(target)], check=True)
    subprocess.run([str(target.resolve())], check=True)
    for path in (catalogue / '🦀️.rs', evaluators / '🦀️.rs', catalogue / '🧪️tests' / '🔬️unit' / '🦀️.rs'):
        subprocess.run([*compiler, '-Z', 'parse-crate-root-only', str(path)], check=True)
print(f'Actual Annex A.9.5 kernel passed {len(vectors)} fixture cases and two nonfinite probes')
