from pathlib import Path
import json
import subprocess
import sys
import tempfile
import tomllib

root = Path(sys.argv[1])
catalogue = root / '🧬️schema' / '📐️formulas' / '📇️catalogue'
evaluators = catalogue / '🧮️evaluators'
vectors = json.loads((root / '🧪️tests' / '🧫️fixtures' / 'pipe-support-seismic-factor.json').read_text())
driver = r'''
use pipe_support_seismic_factor::assess;
fn probe(name: &str, scope: &str, source: &str, inputs: [Option<f64>; 5], expected: [Option<f64>; 3], pipe: &str, support: &str) {
    let [radius, thickness, q, force, resistance] = inputs;
    let [max_q, amplification, demand] = expected;
    let Some(actual) = assess(scope, source, radius.zip(thickness), q, force, resistance) else {
        assert_eq!(max_q, None, "{name}");
        return;
    };
    assert_eq!(Some(actual.maximum_q), max_q, "{name}");
    assert_eq!(actual.amplification, amplification, "{name}");
    assert_eq!(actual.support.map(|(computed, _)| computed), demand, "{name}");
    let pipe_status = match actual.selected_q {
        None => "unverified",
        Some(q) if q <= actual.maximum_q => "pass",
        Some(_) => "fail",
    };
    let support_status = match actual.support {
        None => "unverified",
        Some((demand, limit)) if demand <= limit => "pass",
        Some(_) => "fail",
    };
    assert_eq!((pipe_status, support_status), (pipe, support), "{name}");
}
'''
quote = lambda value: json.dumps(value, ensure_ascii=False)
def number(value):
    return 'None' if value is None else f'Some({float(value)!r})'

driver += '#[path = ' + quote(str((evaluators / 'pipe-support-seismic-factor.rs').resolve())) + ']\nmod pipe_support_seismic_factor;\nfn main() {\n'
for row in vectors:
    inputs = ', '.join(number(row[key]) for key in ('radius', 'thickness', 'q', 'force', 'resistance'))
    expected = ', '.join(number(row[key]) for key in ('max_q', 'amplification', 'amplified_force'))
    driver += f"    probe({quote(row['name'])}, {quote(row['scope'])}, {quote(row['source'])}, [{inputs}], [{expected}], {quote(row['pipe_status'])}, {quote(row['support_status'])});\n"
driver += '''    probe("nonfinite geometry", "welded", "analysis", [Some(f64::INFINITY), Some(0.01), Some(2.0), Some(10.0), Some(20.0)], [None; 3], "unverified", "unverified");
    probe("nonfinite amplified force", "welded", "analysis", [Some(0.5), Some(0.01), Some(2.0), Some(f64::MAX), Some(20.0)], [Some(2.0), Some(1.5), None], "pass", "unverified");
}
'''
toolchain = tomllib.loads(Path('rust-toolchain.toml').read_text())['toolchain']['channel']
generated = Path(__file__).parent.parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / 'pipe.rs'
    target = Path(work) / ('pipe.exe' if sys.platform == 'win32' else 'pipe')
    source.write_text(driver)
    compiler = ['repo', 'tools', 'exec', '--light', 'rustup', '--', 'run', toolchain, 'rustc', '--edition=2024']
    subprocess.run([*compiler, str(source), '-o', str(target)], check=True)
    subprocess.run([str(target.resolve())], check=True)
    for path in (catalogue / '🦀️.rs', evaluators / '🦀️.rs', catalogue / '🧪️tests' / '🔬️unit' / '🦀️.rs'):
        subprocess.run([*compiler, '-Z', 'parse-crate-root-only', str(path)], check=True)
print(f'Actual EN 1998-4 pipeline support kernel passed {len(vectors)} fixture cases and two nonfinite probes')
