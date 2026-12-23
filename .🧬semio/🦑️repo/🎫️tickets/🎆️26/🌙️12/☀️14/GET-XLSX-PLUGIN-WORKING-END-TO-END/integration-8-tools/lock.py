"""Reconciles the lock rows against the stage on copies and puts the XLSX lock into it. Usage: lock.py <stage> <work>"""
import os, shutil, subprocess, sys

S, W = sys.argv[1:3]
HERE = os.path.dirname(os.path.abspath(__file__))
LOCK = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock'
os.makedirs(W + '/locks', exist_ok=True)
result = subprocess.run([sys.executable, HERE + '/../split-base-tools/locks.py'], env={**os.environ, 'COMBINED': S, 'LOCKOUT': W + '/locks'}, capture_output=True, encoding='utf-8')
open(W + '/locks/report.txt', 'w', encoding='utf-8').write(result.stdout + result.stderr)
computed = W + '/locks/' + LOCK.replace('/', '_')[-90:] + '.after'
if result.returncode or not os.path.exists(computed):
    sys.exit('the XLSX lock was not reconciled, see ' + W + '/locks/report.txt')
for line in result.stdout.splitlines():
    if 'FAILED' in line:
        print('another workspace lock was not reconciled:', line.strip())
assert os.path.exists(f'{S}/tree/{LOCK}'), 'integration-7 no longer carries the XLSX lock'
shutil.copyfile(computed, f'{S}/tree/{LOCK}')
print('lock rows', result.stdout.count('+row'), 'written')
