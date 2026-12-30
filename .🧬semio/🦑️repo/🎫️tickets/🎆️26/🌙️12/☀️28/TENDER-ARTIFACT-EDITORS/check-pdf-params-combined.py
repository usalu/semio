from pathlib import Path
import os, subprocess, sys
try:
    import resource
except ImportError:
    resource = None
here = Path(__file__).resolve().parent
out = here / '🗑️generated'
env = os.environ.copy()
env.update(NATIVE_TYPES_TARGET=str(out / 'native-types/hub'), CARGO_PROFILE_DEV_DEBUG='0', CARGO_PROFILE_TEST_DEBUG='0', CARGO_INCREMENTAL='0')
cmd = ['sh', str(here / 'native-types-cargo.sh'), 'test', '-j1', '--offline', '--locked', '--manifest-path', str(out / 'allocator-proof/Cargo.toml'), '--features', 'allocator-refusal,combined-copy', '--test', 'paid-proof', '--quiet']
result = subprocess.run(cmd, env=env, cwd=here, capture_output=True, text=True)
(out / 'pdf-params-combined.log').write_text(result.stdout + result.stderr)
print(result.stdout, end='')
if result.returncode: print('diagnostics captured in pdf-params-combined.log')
print('combined proof test exit=', result.returncode, 'maxrss=', resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss if resource else 'unavailable')
sys.exit(result.returncode)
