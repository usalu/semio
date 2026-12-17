"""🧪 Compile the guest's paired controls against installed original job and IO libraries."""
from pathlib import Path
import subprocess, json, sys
t = Path(__file__).parent
g = t / '🗑️generated'
d = g / 'target/b/debug/build'
args = ['rustc','--crate-name','io_check','--edition=2021',str(t/'io-check.rs'),'-o',str(g/'io-check'),'-Zthreads=1','-Adead_code']
lookup = {p.read_text():p for p in d.glob('*/*/fingerprint/lib-*') if not p.suffix}
seen = {}
def visit(f):
    if f in seen.values(): return
    name = f.stem[4:]
    seen[name] = f
    lib = f.parent.parent/'out'
    args.extend(['-L','dependency='+str(lib)])
    for _,dep,_,fp in json.loads(f.read_text())['deps']:
        if dep.startswith('build_script_'):continue
        key = fp.to_bytes(8,'little').hex()
        if key not in lookup:
            lookup[key] = next(p for p in (d/dep.replace('_','-')).glob('*/fingerprint/lib-*') if not p.suffix and p.read_text()==key)
        visit(lookup[key].with_suffix('.json'))
visit(max((f for f in (d/"semio-framework-job").glob("*/fingerprint/lib*.json") if "testkit" in json.loads(f.read_text())["features"]),key=lambda f:f.stat().st_mtime))
value = seen["semio_framework_value"].with_suffix("").read_text()
visit(next(f for f in (d/"semio-framework-io-control").glob("*/fingerprint/lib*.json") if any(name=="semio_framework_value" and fp.to_bytes(8,"little").hex()==value for _,name,_,fp in json.loads(f.read_text())["deps"])))
for name in ['semio_framework_job_testing_caller','semio_framework_job','semio_framework_job_receiving','semio_framework_io_control','semio_framework_value','semio_framework_value_native_owned']:
    lib = seen[name].parent.parent/'out'
    for ext in ['rlib','rmeta']:
        args.extend(['--extern',name+'='+str(next(lib.glob('lib*.'+ext)))])
subprocess.check_call(args)
sys.exit(subprocess.call([str(g/"io-check")]))
