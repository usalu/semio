from pathlib import Path
import json
import subprocess
import sys
import tempfile
import tomllib

root = Path(sys.argv[1])
catalogue = root / '🧬️schema' / '📐️formulas' / '📇️catalogue'
evaluators = catalogue / '🧮️evaluators'
vectors = json.loads((root / '🧪️tests' / '🧫️fixtures' / 'tank-base-plate-membrane.json').read_text())
driver = r'''
use tank_base_plate_membrane::{Assessment, Plate};
fn probe(name: &str, basis: &str, source: &str, fields: [Option<f64>; 6], expected: (&str, Option<f64>)) {
    let plate = match fields {
        [Some(radius), Some(separation), Some(thickness), Some(modulus), Some(poisson), Some(pressure)] =>
            Some(Plate { radius, separation, thickness, modulus, poisson, pressure }),
        _ => None,
    };
    match tank_base_plate_membrane::assess(basis, source, plate) {
        Assessment::Estimate(stress) => {
            assert_eq!(expected.0, "estimate", "{name}");
            let value = expected.1.unwrap();
            assert!((stress - value).abs() <= 1e-8 * value.max(1.0), "{name}: {stress} != {value}");
        }
        Assessment::AnalysisRequired => assert_eq!(expected.0, "analysis-required", "{name}"),
        Assessment::Unverified => assert_eq!(expected.0, "unverified", "{name}"),
    }
}
'''
quote = lambda value: json.dumps(value, ensure_ascii=False)
def number(value):
    return 'None' if value is None else f'Some({float(value)!r})'

driver += '#[path = ' + quote(str((evaluators / 'tank-base-plate-membrane.rs').resolve())) + ']\nmod tank_base_plate_membrane;\nfn main() {\n'
for row in vectors:
    inputs = ', '.join(number(row[key]) for key in ('radius', 'separation', 'thickness', 'modulus', 'poisson', 'pressure'))
    expected = f"({quote(row['status'])}, {number(row.get('stress_pa'))})"
    driver += f"    probe({quote(row['name'])}, {quote(row['basis'])}, {quote(row['source'])}, [{inputs}], {expected});\n"
driver += '''    probe("nonfinite Poisson ratio", "membrane", "analysis", [Some(10.0), Some(0.7), Some(0.02), Some(210e9), Some(f64::NAN), Some(90000.0)], ("unverified", None));
    probe("overflowing stress", "membrane", "analysis", [Some(10.0), Some(0.7), Some(f64::MIN_POSITIVE), Some(210e9), Some(0.3), Some(f64::MAX)], ("unverified", None));
}
'''
toolchain = tomllib.loads(Path('rust-toolchain.toml').read_text())['toolchain']['channel']
generated = Path(__file__).parent.parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / 'membrane.rs'
    target = Path(work) / ('membrane.exe' if sys.platform == 'win32' else 'membrane')
    source.write_text(driver)
    compiler = ['repo', 'tools', 'exec', '--light', 'rustup', '--', 'run', toolchain, 'rustc', '--edition=2024']
    subprocess.run([*compiler, str(source), '-o', str(target)], check=True)
    subprocess.run([str(target.resolve())], check=True)
    for path in (catalogue / '🦀️.rs', evaluators / '🦀️.rs', catalogue / '🧪️tests' / '🔬️unit' / '🦀️.rs'):
        subprocess.run([*compiler, '-Z', 'parse-crate-root-only', str(path)], check=True)
print(f'Actual Annex A.9.4 kernel passed {len(vectors)} fixture cases and two nonfinite probes')
