#!/usr/bin/env python3
"""🏁️ The final live test: live-final.py <gateway> <catalog> [<models folder>]. Starts by itself as the plugin build finishes plugins: one plugin, one harness process and one gateway at a time (memory is free again between plugins), all checks of every editor kind.
Results: 🗑️generated/G/final/<kind>.json and table.md, copied to .cache/native-mcp/safety/live-results/final. A new start goes on where it stopped: a finished check is never repeated or lost. One line per plugin in safety/live-final.txt."""
import collections, fcntl, json, os, re, subprocess, sys, time
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(T + '/../../../../../../..'); os.chdir(ROOT)
C = ROOT + '/.cache/native-mcp'; SAFE = C + '/safety'; os.makedirs(SAFE + '/live-results/final', exist_ok=True)
gateway, catalog = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
sys.argv = sys.argv if '--check' not in sys.argv else [a for a in sys.argv if a != '--check'] + ['--check']
models = os.path.abspath(sys.argv[3]) if len(sys.argv) > 3 and sys.argv[3] != '--check' else C + '/final-build/models'
# the catalog must describe every plugin of the roster, or its kinds cannot even be created
named = {row['pluginId'] for row in json.load(open(catalog + '/🔌️plugins.json', encoding='utf8'))}
OUT = SAFE + '/live-final.txt'
if subprocess.run([sys.executable, T + '/view-guard.py', 'check']).returncode: sys.exit('the build must be of the frozen view')
if '--check' in sys.argv:
    rows = json.load(open(T + '/editor-roster.json', encoding='utf8'))['artifactKinds']
    print(f"{len(plugins)} plugins, {len(rows)} kinds; with a model: {' '.join(p for p in plugins if any(os.path.exists(f'{models}/{p}{s}/location.local-test.json') for s in ('-lean', ''))) or '-'}; catalog {catalog}: {len(named)} entries; gateway {'there' if os.path.exists(gateway) else 'MISSING'}")
    sys.exit(0)
lock = open(SAFE + '/live-final.lock', 'w')
try: fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
except OSError: sys.exit('another live-final run holds the machine')
node = subprocess.run(['sh', '-c', 'ls -d "$HOME"/.local/share/semio/node/*/bin/node | head -1'], capture_output=True, text=True).stdout.strip() or 'node'
plugins = sorted({row['owningPlugin'] for row in json.load(open(T + '/editor-roster.json', encoding='utf8'))['artifactKinds']})
def say(text): open(OUT, 'a', encoding='utf8').write(time.strftime('%T ') + text + '\n')
if set(plugins) - named: sys.exit(f"the catalog lacks {len(set(plugins) - named)} of {len(plugins)} plugins: {' '.join(sorted(set(plugins) - named))}")
def model(plugin): return next((path for path in (f'{models}/{plugin}-lean/location.local-test.json', f'{models}/{plugin}/location.local-test.json') if os.path.exists(path)), None)
def done(): return set(re.findall(r'^\S+ done (\S+):', open(OUT, encoding='utf8').read(), re.M)) if os.path.exists(OUT) else set()
def free_mib():
    text = subprocess.run(['vm_stat'], capture_output=True, text=True).stdout
    size = int(re.search(r'page size of (\d+)', text)[1])
    return sum(int(re.search(rf'Pages {name}:\s+(\d+)', text)[1]) for name in ('free', 'inactive', 'speculative')) * size // (1 << 20)
tries, waited = collections.Counter(), time.time()
while True:
    finished = done()
    ready = [p for p in plugins if p not in finished and model(p) and tries[p] < 3]
    if not ready:
        if all(p in finished or tries[p] >= 3 for p in plugins): break
        if time.time() - waited > 6 * 3600: break
        time.sleep(60); continue
    plugin = ready[0]; tries[plugin] += 1; waited = time.time()
    while sys.platform == 'darwin' and free_mib() < 4096: time.sleep(30)
    began = time.time(); log = f'{SAFE}/live-final-{plugin}.log'
    with open(log, 'a', encoding='utf8') as out:
        try: code = subprocess.run([node, T + '/all-editors.mjs', '--gateway', gateway, '--catalog', catalog, '--models', model(plugin), '--timeout', '300', '--out', 'final', '--resume', plugin], stdout=out, stderr=subprocess.STDOUT, timeout=14400).returncode
        except subprocess.TimeoutExpired: code = 'time'
    counts = collections.Counter(); failed = set(); kinds = 0
    for row in json.load(open(T + '/editor-roster.json', encoding='utf8'))['artifactKinds']:
        path = f"{SAFE}/live-results/final/{re.sub(r'[^A-Za-z0-9._-]', '-', row['artifactKind'])}.json"
        if row['owningPlugin'] != plugin or not os.path.exists(path): continue
        record = json.load(open(path, encoding='utf8')); kinds += bool(record.get('done'))
        for name, check in record['checks'].items():
            counts[check['status']] += 1
            if check['status'] in ('fail', 'budget'): failed.add(name)
    total = sum(row['owningPlugin'] == plugin for row in json.load(open(T + '/editor-roster.json', encoding='utf8'))['artifactKinds'])
    say(f"{'done' if kinds == total else 'unfinished'} {plugin}: {kinds}/{total} kinds, {dict(counts)} | exit {code}, {round((time.time() - began) / 60)} min | not passed: {', '.join(sorted(failed)) or '-'}")
say(f"end: {len(done())} of {len(plugins)} plugins done; without a model: {' '.join(p for p in plugins if not model(p)) or '-'}")
