import json, os, re, subprocess
from pathlib import Path

root = Path.cwd()
ticket = Path(__file__).parent
base = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema'
provider = (base / '💡️inferences/🧭️cell-address/🦀️.rs').read_text()
consumer = (base / '🧬️mutations/🦀️.rs').read_text()
module = consumer.split('pub mod cell_address {', 1)[1].split('\n}', 1)[0]
fixture = json.loads((ticket / 'xlsx-boundary.json').read_text())
functions, types = fixture['requiredFunctions'], fixture['requiredTypes']
for kind, names in [('fn', functions), ('(?:struct|enum)', types)]:
    for name in names:
        assert re.search(r'\bpub\s+' + kind + r'\s+' + name + r'\b', provider), name
        assert re.search(r'\b' + name + r'\b', module), name
for name in fixture['absent']:
    assert not re.search(r'\b' + name + r'\b', module), name
out = ticket / '🗑️generated/xlsx-boundary'
out.mkdir(parents=True, exist_ok=True)
source = 'mod provider {' + ''.join('pub fn ' + x + '() {}' for x in functions) + ''.join('pub struct ' + x + ';' for x in types) + '}\nmod boundary {pub use super::provider::{' + ','.join(functions + types) + '};}\nfn main(){' + ''.join('boundary::' + x + '();' for x in functions) + ''.join('let _ = std::mem::size_of::<boundary::' + x + '>();' for x in types) + '}'
(out / 'check.rs').write_text(source)
compiler = [os.environ['XLSX_RUSTC']] if os.environ.get('XLSX_RUSTC') else ['repo', 'tools', 'exec', 'rustc', '--']
subprocess.run(compiler + ['--edition=2021', str(out / 'check.rs'), '-o', str(out / 'check')], check=True)
print('XLSX boundary names and Rust re-exports verified')
