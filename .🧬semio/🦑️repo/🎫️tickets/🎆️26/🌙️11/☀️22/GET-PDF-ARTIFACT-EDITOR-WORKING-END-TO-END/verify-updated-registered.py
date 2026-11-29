"""🧾 Verify registered PDF behavior with the freshly linked app and independent file readers."""
from pathlib import Path
import os
import re
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
g = ticket / '🗑️generated'
root = Path.cwd().resolve()
log = g / 'current-real-world-after-graft.log'
p = next(root.glob('✏️s/*plugins/*stdio/*artifacts/*pdf/*standards/*1.7/*subsets/*base'))
manifest = next(p.glob('*schema/*snapshot/*tests/*pdf-snapshot-value/*packages/*rust'))
fixtures = next(p.glob('*tests/*fixtures/*real-world'))
saved = g / 'thesis-close-event'
env = dict(os.environ, RUST_MIN_STACK='67108864', CARGO_MANIFEST_DIR=str(manifest), SEMIO_PDF_REAL_WORLD_DIR=str(saved))
relinked_result = 0
while True:
    with log.open('rb') as f:
        f.seek(max(0, log.stat().st_size - 1_048_576))
        last = f.read().decode(errors='replace')
    launched = re.search(r'Running unittests [^\n]+? \(([^\n]+)\)', last)
    if launched:
        binary = root / launched.group(1)
        if 'test result:' in last or 'fatal runtime error' in last:
            break
    if 'error: could not compile' in last:
        command = g / 'registered-link/command.json'
        if 'signal: 15' not in last and 'SIGTERM' not in last:
            sys.exit(last[-4800:])
        stamp = (g / 'native-save-other-laws.log').stat().st_ctime
        if command.stat().st_mtime < stamp - 3600:
            sys.exit('Current linker capture missing')
        subprocess.run([sys.executable, ticket / 'relink-current-tests.py', '--link-only'], check=True)
        binary = g / 'pdf-registered-updated-stock'
        with (g / 'relinked-real-world.log').open('w') as f:
            result = subprocess.run([binary, 'registered_real_world_', 'registered_pdf_with_outlines_names_labels_and_links', '--test-threads=1','--nocapture'], env=env, stdout=f, stderr=f)
        relinked_result = result.returncode
        print('relinked real-world tests', result.returncode, flush=True)
        break
    time.sleep(4)
print(binary, flush=True)
runs = [relinked_result]
for case in ('a_freshly_born_pdf_app', 'media_in_of_a_small_pdf_reaches_its_mount_through_the_real_runtime_under_the_interactive_grant'):
    with (g / (case + '-updated.log')).open('w') as f:
        result = subprocess.run([binary, case, '--nocapture'], stdout=f, stderr=f, env=env)
    runs.append(result.returncode)
    print(case, result.returncode, flush=True)
for stem, name in [('institution', 'institution diagram'), ('site', 'site plan')]:
    output = saved / (name.replace(' ', '-') + '-saved.pdf')
    if not output.exists() or output.stat().st_mtime < binary.stat().st_mtime:
        print('Missing fresh export', output, flush=True)
        runs.append(1)
        continue
    result = subprocess.run([g/'props-oracle-env/bin/python', ticket/'real-world-oracle.py',next(fixtures.glob('*'+stem+'.pdf')),output,'Edited '+name,'Hello'])
    runs.append(result.returncode)
sys.exit(int(any(runs)))
