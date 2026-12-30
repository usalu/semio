from pathlib import Path
import subprocess
import sys
sys.dont_write_bytecode = True

from source_preview_fixture import cases

root = Path(__file__).parent
live = Path(sys.argv[1]).read_text()
start = live.find('fn source_octet_cost(')
if start < 0:
    start = live.index('fn afford(')
end = live.index('/// 🪟', start)
candidate = live[live.rfind('///', 0, start):end]
old = (root / '🗑️generated' / 'source-preview-old-interest.rs').read_text()
mode = sys.argv[2]
if mode == '--staged':
    candidate = (root / 'source-preview-octets-proposal.rs').read_text() + candidate
    candidate = candidate.replace('bytes.len().saturating_mul(2) + 2', 'source_octet_cost(bytes.len())')
    candidate = candidate.replace('    let mut budget = limit;', '    if binary_source_exceeds(snapshot, limit) { return true; }\n    let mut budget = limit;')
elif mode != '--live':
    raise ValueError(mode)

cases_code = '\n'.join(
    f'    case("{name}",{limit},[{",".join(map(str,lengths))}],{str(name != "small").lower()},{independent});'
    for name, limit, lengths, independent in cases()
    if name in ['small','image','attachment','retained-stream','combined']
)
preamble = (root / 'source-preview-octets-probe.rs').read_text()
out = root / '🗑️generated' / 'source-octets'
out.mkdir(exist_ok=True)
source = out / 'proof.rs'
source.write_text(preamble + '\nmod baseline {use super::*;\n' + old + '\n}\n'
    + candidate + '\nfn main(){\n' + cases_code + '\n}\n')
profile = '--wasi' in sys.argv
target = out / ('proof.wasm' if profile else 'proof')
cmd = ['rustup','run','nightly-2026-07-20','rustc','--edition=2024','-C','opt-level=1',str(source),'-o',str(target)]
if profile:
    cmd.extend(['--target','wasm32-wasip2'])
subprocess.run(cmd, check=True)
if profile:
    subprocess.run(['node', 'node_modules/@bytecodealliance/jco/dist/jco.js','run',str(target),'--jco-dir',str(out/'jco')],check=True)
else:
    subprocess.run([str(target)],check=True)
