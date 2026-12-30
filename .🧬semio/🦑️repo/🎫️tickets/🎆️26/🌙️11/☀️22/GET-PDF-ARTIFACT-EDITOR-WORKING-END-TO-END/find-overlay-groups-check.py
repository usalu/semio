import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
live = Path(sys.argv[1]).read_text()
start = live.index('pub fn highlight_hits')
end = live.index('//#endregion', start)
candidate = live[start:end]
before = (ticket / '🗑️generated' / 'find-overlay-saved.rs').read_text()
if '--staged' in sys.argv:
    marker = '        if !seen.insert(hit.object.as_ref()) { return None; }'
    assert candidate.count(marker) == 1
    candidate = candidate.replace('    let mut seen =', '    let mut previous = None;\n    let mut seen =').replace(marker, '''
        if previous.is_some_and(|earlier| std::sync::Arc::ptr_eq(earlier, &hit.object)) { return None; }
        previous = Some(&hit.object);
'''.strip('\n') + '\n' + marker)
new = candidate.replace('if !seen.insert(hit.object.as_ref())', 'HASHES.fetch_add(1, Relaxed);\n        if !seen.insert(hit.object.as_ref())')
old = before.replace('if !seen.insert(hit.object.as_ref())', 'HASHES.fetch_add(1, Relaxed);\n        if !seen.insert(hit.object.as_ref())')
vectors = json.loads((ticket / 'find-overlay-groups.json').read_text())
controls = []
for vector in vectors:
    rows = vector['hits']
    selected = vector.get('active')
    active = rows[selected][0] if selected is not None and 0 <= selected < len(rows) else None
    first = {}
    for address, offset, _ in rows:
        first.setdefault(address, offset)
    expected = [(f'{address}.hit{offset}', address == active) for address, offset in first.items() if address != 'absent']
    items = ','.join(f'({json.dumps(address)},{offset},{group})' for address, offset, group in rows)
    oracle = ','.join(f'({json.dumps(key)},{str(color).lower()})' for key, color in expected)
    choice = 'None' if selected is None else f'Some({selected})'
    controls.append(f'control(&[{items}],{choice},&[{oracle}]);')
source = (ticket / 'find-overlay-probe.rs').read_text().replace('CONTROL_VECTORS', '\n'.join(controls))
out = ticket / '🗑️generated' / 'find-overlay-groups'
out.mkdir(exist_ok=True)
code = out / 'proof.rs'
code.write_text(source + '\nmod old {use super::*;\n' + old + '\n}\n' + new)
wasm = '--wasi' in sys.argv
output = out / ('proof.wasm' if wasm else 'proof')
cmd = ['rustup','run','nightly-2026-07-20','rustc','--edition=2024','-C','opt-level=2',str(code),'-o',str(output)]
if wasm:
    cmd.extend(['--target','wasm32-wasip2'])
subprocess.run(cmd, check=True)
if wasm:
    subprocess.run(['node','node_modules/@bytecodealliance/jco/dist/jco.js','run',str(output),'--jco-dir',str(out/'jco')],check=True)
else:
    subprocess.run([str(output)],check=True)
