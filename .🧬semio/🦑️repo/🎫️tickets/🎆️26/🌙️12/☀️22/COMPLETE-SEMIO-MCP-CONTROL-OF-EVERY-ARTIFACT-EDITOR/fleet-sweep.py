#!/usr/bin/env python3
"""🧹️ Checks crates of the published tree on fleet workers: python3 fleet-sweep.py <round> [--parallel=4] [--workers=g1-m11,…] [crate…]; without crates the gateway and then every crate of crates-plugins.txt.
Each check is `repo fleet run --on <worker> cargo check --lib -- <folder>`. A launch needs a live replica cut of this machine (valid 30 s), so launches wait for one; a worker that cannot take a check
rests for 3 s and the crate goes back to the queue. One log per crate and results.tsv in 🗑️generated/live-tree/<round>."""
import collections, json, os, re, subprocess, sys, time
os.chdir('/Users/ueli/Documents/semio')
T = os.path.dirname(os.path.abspath(__file__)); arguments = [a for a in sys.argv[2:] if not a.startswith('--')]
OUT = f'{T}/🗑️generated/live-tree/{sys.argv[1]}'; os.makedirs(OUT, exist_ok=True)
parallel = int(next((a[11:] for a in sys.argv if a.startswith('--parallel=')), 4))
index = dict(l.rstrip('\n').split('\t') for l in open(f'{T}/🗑️generated/shared/crates.tsv', encoding='utf8'))
crates = arguments or ['semio-os-mcp', *open(f'{T}/crates-plugins.txt', encoding='utf8').read().split()]
own = json.load(open('.cache/f/machine.json'))['originId']
workers = next((a[10:] for a in sys.argv if a.startswith('--workers=')), 'g1-m11,g1-m21,g1-m13,g1-m15').split(',')
workers = [w for w in workers if w != own]
REFUSED = re.compile(r'no live replica cut|no ready checkout candidate|has no registration|no worker could take|"code": "(?:unavailable|busy|no-cut|behind|no-headroom|not-ready|infrastructure|cancelled)|does not hold the revision|cannot take|infrastructure failed|could not promote|scheduler status timed out|refused by the launcher|exceeded \d+ ms waiting')
rest, running, tries = collections.defaultdict(float), {}, collections.Counter()
queue = collections.deque(c for c in crates if os.path.exists(index.get(c, '')))
for c in crates:
    if c not in queue: print('no manifest in live for', c, flush=True)
def fresh():
    try: return time.time() * 1000 - json.load(open('.cache/f/replica-cut.json'))['wallMs'] < 26000
    except (OSError, ValueError, KeyError): return False
ranked = 0
def rank():
    """🥇️ Puts the workers with the most free memory first, read from the fleet's host table at most every 90 s and only while no cut is fresh."""
    global ranked
    if time.time() - ranked < 90: return
    ranked = time.time()
    try: hosts = json.loads(subprocess.run(['repo', 'fleet', 'status', '--section=hosts', '--json', '--language=en'], capture_output=True, text=True, timeout=40, stdin=subprocess.DEVNULL).stdout)['workers']
    except (ValueError, KeyError, subprocess.TimeoutExpired): return
    free = {h['origin']: (h.get('memory') or {}).get('availableMegabytes') or 0 for h in hosts if h.get('state') not in ('offline', 'unknown') and h.get('platform') == 'darwin'}
    workers.sort(key=lambda w: -free.get(w, 0))
    print(time.strftime('%H:%M:%S'), 'order', [f'{w}:{free.get(w, 0)}' for w in workers[:6]], flush=True)
results = open(f'{OUT}/results.tsv', 'a', encoding='utf8')
while queue or running:
    for worker, (process, crate, began, log) in list(running.items()):
        if process.poll() is None: continue
        del running[worker]; text = open(log, encoding='utf8', errors='replace').read(); seconds = time.time() - began
        if process.returncode and REFUSED.search(text):
            tries[crate] += 1; rest[worker] = time.time() + (600 if re.search(r'candidate for \S+: (?:stage-held|cargo)', text) else 3); queue.appendleft(crate)
            reason = next((l for l in text.splitlines() if REFUSED.search(l)), '')[:220]
            print(time.strftime('%H:%M:%S'), 'refused', worker, crate, reason, file=open(f'{OUT}/refusals.txt', 'a'), flush=True)
            continue
        errors = len(re.findall(r'^error(?:\[|:)', text, re.M))
        print(time.strftime('%H:%M:%S'), crate, worker, process.returncode, errors, f'{seconds:.0f}s', sep='\t', file=results, flush=True)
    free = [w for w in workers if w not in running and rest[w] < time.time()]
    while queue and free and len(running) < parallel and fresh():
        crate, worker = queue.popleft(), free.pop(0); log = f'{OUT}/{crate}.log'
        command = ['repo', 'fleet', 'run', '--on', worker, '--platform=darwin-arm64', '--seconds=3400', '--language=en', 'cargo', 'check', '--lib', '--', os.path.dirname(index[crate])]
        running[worker] = (subprocess.Popen(command, stdout=open(log, 'wb'), stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL), crate, time.time(), log)
        time.sleep(1)
    if queue and not running and not fresh(): rank()
    time.sleep(1)
print(time.strftime('%H:%M:%S'), 'all done', file=results, flush=True)
