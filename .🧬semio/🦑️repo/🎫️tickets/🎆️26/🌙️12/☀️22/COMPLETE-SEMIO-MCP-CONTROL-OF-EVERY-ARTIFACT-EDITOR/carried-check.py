#!/usr/bin/env python3
"""🧳️ `cargo check` of live on a fleet worker by the carried-source route: python3 carried-check.py <label> <workspace folder or .> <crate[,crate…]> [--source=<digest>] [--tests] [--workers=g1-m15,…]
Without --source the snapshot of live (live-snapshot.py) is sent and its digest is kept in carried/<label>.source. Tries the workers in turn, one every 15 minutes, until one runs the check; sends nothing while hold-sends.txt exists. Log carried/<label>.log, errors carried/<label>.errors, one line in carried/results.tsv."""
import os, re, subprocess, sys, time
os.chdir('/Users/ueli/Documents/semio'); OUT = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree/carried'; os.makedirs(OUT, exist_ok=True)
label, workspace, crates = [a for a in sys.argv[1:] if not a.startswith('--')]
option = lambda name, default: next((a.split('=', 1)[1] for a in sys.argv if a.startswith(f'--{name}=')), default)
source, workers = option('source', None), option('workers', 'g1-m15,g1-m11,g1-m13,g1-m21,g1-m02,g1-m07').split(',')
HOLD = os.path.dirname(os.path.abspath(__file__)) + '/hold-sends.txt'
if os.path.exists(HOLD): print(time.strftime('%H:%M:%S'), label, 'held:', open(HOLD, encoding='utf8').read().strip(), flush=True); sys.exit(3)
log, began, attempt = f'{OUT}/{label}.log', time.time(), 0
RAN = re.compile(r'^(?:error(?:\[|:)|warning:|\s+(?:Checking|Compiling|Finished) )', re.M)
while time.time() - began < 4 * 3600:
    worker = workers[attempt % len(workers)]; attempt += 1
    command = ['repo', 'fleet', 'run', '--on', worker, '--language=en', 'cargo', 'carried', '--platform=darwin-arm64', '--source=' + (source or os.getcwd() + '/.cache/live-tree/src'), '--action=check', '--configuration=prototype', f'--packages={crates}', f'--output={OUT}/{label}', '--lib', *(['--tests'] if '--tests' in sys.argv else []), workspace]
    with open(log, 'w') as f: print(' '.join(command), file=f, flush=True); code = subprocess.run(command, stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL).returncode
    text = open(log, encoding='utf8', errors='replace').read()
    digest = next((d for d in re.findall(r'\b[0-9a-f]{64}\b', text) if os.path.exists(f'.cache/f/remote-operations/carried/{d}.json') and os.path.getmtime(f'.cache/f/remote-operations/carried/{d}.json') > began), None) if source is None else None
    if digest: open(f'{OUT}/{label}.source', 'w').write(digest); source = digest
    if 'lacks or changed the blob' in text: source = None; continue
    if code == 0 or RAN.search(text): break
    reason = [l for l in text.splitlines() if l.strip() and not l.startswith('Run ')][-1:]
    print(time.strftime('%H:%M:%S'), label, worker, code, reason[0][:260] if reason else '', file=open(f'{OUT}/refusals.txt', 'a'), flush=True)
    if os.path.exists(HOLD): sys.exit(3)
    time.sleep(900)
full = next((f'{r}/{n}' for r, _, names in os.walk(f'{OUT}/{label}') for n in names if n == 'cargo.log'), None)
if full: text = open(full, encoding='utf8', errors='replace').read()
errors = re.findall(r'^error(?:\[E\d+\])?: .*(?:\n(?!error|warning).*){0,12}', text, re.M); open(f'{OUT}/{label}.errors', 'w').write('\n\n'.join(errors))
print(time.strftime('%H:%M:%S'), label, worker, f'exit {code}', f'{len(errors)} errors', f'{time.time() - began:.0f}s', source or '', sep='\t', file=open(f'{OUT}/results.tsv', 'a'), flush=True); print(open(f'{OUT}/results.tsv').read().splitlines()[-1])
