"""🔬 Exercise guest contract changes against the last complete native Cargo dependency graph."""
from pathlib import Path
import subprocess, json, sys, os
g = Path(__file__).parent / '🗑️generated'
d = g / 'target/b/debug/build'
poll = '--poll' in sys.argv
package = 'semio-plugin-host-poll' if poll else 'semio-plugin-guest-contract'
source = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🦀️.rs') if poll else Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🦀️.rs')
jobs = '--jobs' in sys.argv
if jobs:
    sys.argv.remove('--jobs')
    package = 'semio-plugin-reactor-jobs'
    source = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/🦀️.rs')
root = max((d / package).glob('*/fingerprint/test-lib-*.json'),key=lambda f:f.stat().st_mtime)
seen = set()
out = g / ('poll-check.rmeta' if poll else 'jobs-check' if jobs else 'contract-check')
args = ['rustc','--crate-name',package.replace('-','_'),'--edition=2021','--test',str(source),'-o',str(out),'-Zthreads=1','-Cdebuginfo=0']
if poll:args.append('--emit=metadata')
def visit(f):
    if f in seen: return
    seen.add(f)
    for _, name, _, fingerprint in json.loads(f.read_text())['deps']:
        if name.startswith('build_script_'): continue
        desired = fingerprint.to_bytes(8,'little').hex()
        stamp = lookup.get(desired)
        assert stamp, (name,desired)
        lib = stamp.parent.parent/'out'
        if f == root:
            artifact = next(p for p in lib.glob('lib*') if p.suffix in ('.rlib','.dylib','.so'))
            args.extend(['--extern',name+'='+str(artifact)])
            if artifact.suffix=='.rlib': args.extend(['--extern',name+'='+str(artifact.with_suffix('.rmeta'))])
        args.extend(['-L','dependency='+str(lib)])
        visit(stamp.with_suffix('.json'))
cache = g / f'{package}-test-deps.json'
if cache.exists() and cache.stat().st_mtime >= root.stat().st_mtime:
    lookup = {k:Path(v) for k,v in json.loads(cache.read_text()).items()}
else:
    lookup = {p.read_text():p for p in d.glob("*/*/fingerprint/lib-*") if not p.suffix}
    cache.write_text(json.dumps({k:str(v) for k,v in lookup.items()}))
visit(root)
os.environ['CARGO_MANIFEST_DIR']=str(source.resolve().parent / '📦️packages/🦀️rust')
os.environ['CARGO_PKG_VERSION']='0.1.0'
response=g/(package+'.args')
response.write_text('\n'.join(args[1:])+'\n')
if subprocess.call([args[0],'@'+str(response)]): sys.exit(1)
if poll:sys.exit(0)
sys.exit(subprocess.call([str(out),'--test-threads=1',*sys.argv[1:]]))
