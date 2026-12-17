from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys

root = Path(__file__).resolve().parents[7]
receipt = json.loads((root / '.cache/f/runs/20261213T071739376Z-91938-yxt5d5/run.json').read_text())
assert receipt['exitCode'] == 0 and receipt['state'] == 'finished'
line = next(line for line in receipt['result'] if line.strip().startswith('Executable unittests '))
relative = line.rsplit('(', 1)[1].removesuffix(')')
executable = root / relative
assert executable.is_file()
digest = hashlib.sha256(executable.read_bytes()).hexdigest()
print(f'compiled-test sha256={digest} path={executable}', flush=True)
package = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust'
env = os.environ.copy()
env['CARGO_MANIFEST_DIR'] = str(package)
env['CARGO_PKG_NAME'] = 'semio-s-artifact-norm-din18599-editor'
result = subprocess.run([str(executable), '--test-threads=1'], cwd=package, env=env)
assert hashlib.sha256(executable.read_bytes()).hexdigest() == digest
sys.exit(result.returncode)
