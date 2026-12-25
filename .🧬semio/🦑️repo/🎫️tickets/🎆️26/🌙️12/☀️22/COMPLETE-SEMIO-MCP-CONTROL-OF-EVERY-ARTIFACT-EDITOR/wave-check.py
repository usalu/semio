#!/usr/bin/env python3
"""🌊️ Checks the 50 plugin components of the model wave on fleet workers from one frozen source, before the local builds: python3 wave-check.py <source folder without links | digest> [--parallel=3] [--portion=8] [--workers=any,…] [--only=plugin,…] [--plan]
Each portion is one `repo fleet run … cargo carried --action=check --target=wasm32-wasip2` over components of the workspace 🌎️hub. The first request sends the folder, all others name its digest. A portion that fails is split in halves until every plugin has passed or failed by itself, because Cargo stops soon after the first broken crate.
Results in 🗑️generated/live-tree/wave-check/<digest>/: <plugin>.txt with its errors, results.tsv, summary.md. Compiled units stay on a worker, so repeats are short."""
import collections, concurrent.futures as cf, json, os, re, subprocess, sys, threading, time
if os.path.exists(os.path.dirname(os.path.abspath(__file__)) + '/hold-sends.txt') and '--plan' not in sys.argv: sys.exit('held: see hold-sends.txt')
os.chdir('/Users/ueli/Documents/semio'); T = os.path.dirname(os.path.realpath(__file__)); ROOT = f'{T}/🗑️generated/live-tree/wave-check'; os.makedirs(ROOT, exist_ok=True)
option = lambda name, default: next((a.split('=', 1)[1] for a in sys.argv if a.startswith(f'--{name}=')), default)
source = next(a for a in sys.argv[1:] if not a.startswith('--')); size, parallel = int(option('portion', 8)), int(option('parallel', 3)); workers = option('workers', 'any,g1-m15,g1-m13,g1-m11,g1-m21,g1-m02,g1-m07').split(',')
FIRST = 'draw norm-eurocode stdio-bim space layout'.split(); ALONE = {'process': '🌎️hub', 'sourcing': '🌎️hub/🧩️compositions/🪵️sourcing', 'playbook-module-procedural': '✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural'}; LAST = []
BUN = os.path.expanduser('~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun')
roster = json.load(open(f'{T}/editor-roster.json', encoding='utf8'))['plugins']; roster = {p['pluginId']: p for p in (roster.values() if isinstance(roster, dict) else roster)}
estimate = re.findall(r'(?m)^ *\d+ ([a-z0-9-]+): ', subprocess.run([BUN, f'{T}/native-models.mjs', 'estimate'], capture_output=True, text=True).stdout)
order = FIRST + [p for p in estimate if p not in FIRST and p not in ALONE] + list(ALONE)
if option('only', ''): order = option('only', '').split(',')

unknown = [p for p in order if p not in roster]; assert not unknown, unknown
package = {p: roster[p]['packageName'] for p in order}; shared = [p for p in order if p not in ALONE]; portions = [shared[i:i + size] for i in range(0, len(shared), size)]; portions[1:1] = [[p] for p in order if p in ALONE]; portions = [p for p in portions if p]
tree = os.path.abspath(option('tree', source if os.path.isdir(source) else '.cache/native-mcp/src'))
def closures():
    """🕸️ For every plugin the path crates its component needs, optional ones left out, read from the manifests of the source."""
    import runpy
    os.environ['CHECK_TREE'] = tree; out, sys.stdout, err, sys.stderr = sys.stdout, open(os.devnull, 'w'), sys.stderr, open(os.devnull, 'w')
    try: M = runpy.run_path(f'{T}/live-manifests.py')
    finally: sys.stdout, sys.stderr = out, err; os.chdir('/Users/ueli/Documents/semio')
    manifests, text, owner_of, roots = M['manifests'], M['text'], M['owner_of'], M['roots']; name = lambda d: text(manifests[d].get('package', {}).get('name')); edges = {}
    for d, tables in manifests.items():
        edges[d] = set()
        for table, rows in tables.items():
            single = re.match(r'(.*dependencies)\.([\w-]+)$', table); kind = single.group(1) if single else table
            if not kind.endswith('dependencies') or kind.endswith('dev-dependencies') or table.startswith('workspace'): continue
            for key, value in ({single.group(2): ', '.join(f'{k} = {v}' for k, v in rows.items())} if single else rows).items():
                if re.search(r'\boptional\s*=\s*true', value): continue
                base = d
                if key.endswith('.workspace') or re.search(r'\bworkspace\s*=\s*true', value): base = owner_of[d]; value = roots.get(base, {}).get('workspace.dependencies', {}).get(key.replace('.workspace', ''), '')
                path = re.search(r'\bpath\s*=\s*"([^"]+)"', value)
                if path: edges[d].add(os.path.normpath(f'{base}/{path.group(1)}'))
    result = {}
    for p in order:
        seen, queue = set(), [os.path.normpath(roster[p]['cratePath'])]
        while queue:
            d = queue.pop()
            if d in seen or d not in edges: continue
            seen.add(d); queue += edges[d]
        result[p] = {name(d) for d in seen}
    return result
if '--needs' in sys.argv: json.dump({p: sorted(v) for p, v in closures().items()}, sys.stdout); sys.exit()
needs = {p: set(v) for p, v in json.loads(subprocess.run([sys.executable, os.path.realpath(__file__), *[a for a in sys.argv[1:] if a != '--plan'], '--needs'], capture_output=True, text=True).stdout).items()}
if '--plan' in sys.argv:
    print(len(order), 'plugins,', len(portions), 'portions'); [print(i + 1, ' '.join(p)) for i, p in enumerate(portions)]; print('crates below each plugin:', min(len(v) for v in needs.values()), 'to', max(len(v) for v in needs.values())); print('missing manifests:', [p for p in order if os.path.isdir(source) and not os.path.isfile(f"{source}/{roster[p]['cratePath']}/Cargo.toml")]); sys.exit()
SENT = '.cache/f/remote-operations/carried'; RAN = re.compile(r'^(?:error(?:\[|:)|warning:|\s+(?:Checking|Compiling|Finished) )', re.M); lock, digest = threading.Lock(), source if re.fullmatch(r'[0-9a-f]{64}', source) else None
work = f"{ROOT}/{digest[:12] if digest else time.strftime('%H%M%S')}"; os.makedirs(work, exist_ok=True); verdict, turn, known = {}, 0, {}
def say(*parts):
    with lock: print(time.strftime('%H:%M:%S'), *parts, sep='\t', file=open(f'{work}/results.tsv', 'a', encoding='utf8'), flush=True); print(time.strftime('%H:%M:%S'), *parts, flush=True)
def run(plugins):
    """🏃️ One request over some plugins, repeated until a worker has really run it: exit code and output."""
    global digest, turn
    began, memory = time.time(), []
    while True:
        while True:
            seen = subprocess.run(['ps', '-axww', '-o', 'command'], capture_output=True, text=True, errors='replace').stdout
            if len(set(re.findall(r'wave-check/\S+/logs/([\w-]+)', seen))) < parallel: break
            time.sleep(5)
        with lock:
            worker = workers[turn % len(workers)]; turn += 1
        out = f'{work}/logs/{plugins[0]}-{len(plugins)}-{os.getpid()}-{turn}'; os.makedirs(out, exist_ok=True)
        command = ['repo', 'fleet', 'run', '--on', worker, '--language=en', *memory, 'cargo', 'carried', '--platform=darwin-arm64', f'--source={digest or os.path.abspath(source)}', '--action=check', '--configuration=prototype', '--target=wasm32-wasip2', '--packages=' + ','.join(package[p] for p in plugins), f'--output={out}', '--lib', ALONE.get(plugins[0], '🌎️hub')]
        with open(f'{out}/output.log', 'w') as f: r = subprocess.Popen(command, stdout=f, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        spoke, lines = time.time(), 0
        while r.poll() is None:
            time.sleep(2); heard = open(f'{out}/output.log', encoding='utf8', errors='replace').read(); now = sum(not l.startswith('[') for l in heard.splitlines())
            if now != lines or 'running on' not in heard: spoke, lines = time.time(), now
            elif time.time() - spoke > 600: r.terminate(); memory = ['--memory=3072']; say('stalled', f'{worker}, no compiler output for 10 min, sent again with 3072 MB', ' '.join(plugins)); break
            if digest is None: digest = (re.search(r'name it again with --source=([0-9a-f]{64})', open(f'{out}/output.log', encoding='utf8', errors='replace').read()) or [None, None])[1]
        r.wait()
        text = open(f'{out}/output.log', encoding='utf8', errors='replace').read()
        if time.time() - spoke > 600: continue
        if digest is None: digest = (re.search(r'name it again with --source=([0-9a-f]{64})', text) or [None, None])[1]
        if 'lacks or changed the blob' in text and os.path.isdir(source): digest = None; continue
        log = next((f'{a}/{n}' for a, _, names in os.walk(out) for n in names if n == 'cargo.log'), None)
        if log: text += '\n' + open(log, encoding='utf8', errors='replace').read()
        lost = r.returncode and 'could not compile' not in text and re.search(r'no worker could take the operation|timed out', text)
        if r.returncode == 0 or RAN.search(text) and not lost: return r.returncode, text, time.time() - began
        with lock: print(time.strftime('%H:%M:%S'), worker, plugins[0], len(plugins), ([l for l in text.splitlines() if l.strip() and not l.startswith('Run ')] or [''])[-1][:240], file=open(f'{work}/refusals.txt', 'a', encoding='utf8'), flush=True)
        if time.time() - began > 5 * 3600: return -1, text, time.time() - began
        time.sleep(8)
def blocked(plugins):
    """⛔️ Settles the plugins that need a crate already known to be broken and returns the others."""
    for p in plugins:
        hit = sorted(c for c in known if c in needs[p] and c != package[p])
        if hit and p not in verdict:
            verdict[p] = ('blocked', '', hit); open(f'{work}/{p}.txt', 'w', encoding='utf8').write(f'{p} ({package[p]}), source {digest}\nnot checked: it needs {", ".join(hit)}, which does not compile\n\n' + '\n\n'.join(known[c] for c in hit))
    return [p for p in plugins if p not in verdict]
def check(plugins):
    plugins = blocked(plugins)
    if not plugins: return
    code, text, seconds = run(plugins)
    if re.search(r'target may not be installed|needs to be updated but --locked|failed to select a version|failed to load manifest|did not match any packages', text): say('NOT A PLUGIN ERROR', f'{seconds:.0f}s', ' '.join(plugins), next(l for l in text.splitlines() if re.search(r'may not be installed|--locked was|--locked|failed to|did not match', l))[:300]); os._exit(3)
    broken = sorted(set(re.findall(r'could not compile `([^`]+)`', text)))
    say('ok' if code == 0 else 'failed', f'{seconds:.0f}s', ' '.join(plugins), ' '.join(broken))
    if code == 0: verdict.update({p: ('ok', '', []) for p in plugins}); return
    built = set(re.findall(r'"name":"(\w+_component)"', '\n'.join(l for l in text.splitlines() if l.startswith('{"reason":"compiler-artifact"'))))
    done = [p for p in plugins if package[p].replace('-', '_') in built]
    if done: verdict.update({p: ('ok', '', []) for p in done}); say('ok', 'component finished in the failed run', ' '.join(done)); plugins = [p for p in plugins if p not in done]
    if not plugins: return
    errors = '\n\n'.join(re.findall(r'^error(?:\[E\d+\])?: .*(?:\n(?!error|warning).*){0,16}', text, re.M))
    for c in broken: known.setdefault(c, errors)
    if broken and len(blocked(plugins)) < len(plugins): check(plugins); return
    if len(plugins) == 1:
        verdict[plugins[0]] = ('failed', errors, broken)
        open(f'{work}/{plugins[0]}.txt', 'w', encoding='utf8').write(f"{plugins[0]} ({package[plugins[0]]}), source {digest}\nfailing crates: {' '.join(broken) or 'see output'}\n\n{errors or text[-6000:]}\n"); return
    half = (len(plugins) + 1) // 2; check(plugins[:half]); check(plugins[half:])
with cf.ThreadPoolExecutor(parallel) as pool:
    jobs = [pool.submit(check, portions[0])]
    while digest is None and not jobs[0].done(): time.sleep(1)
    jobs += [pool.submit(check, p) for p in portions[1:]]
    for j in jobs: j.result()
by = collections.defaultdict(list); [by[c].append(p) for p, v in verdict.items() for c in v[2]]
with open(f'{work}/summary.md', 'w', encoding='utf8') as f:
    print(f'# 🌊️ Wave check of source `{digest}`\n\n{sum(v[0] == "ok" for v in verdict.values())} of {len(order)} plugins compile for wasm32-wasip2 (check, not build).\n\n| Plugin | Result | Failing crates |\n|---|---|---|', file=f)
    for p in order: print(f'| {p} | {verdict[p][0]} | {" ".join(verdict[p][2])} |', file=f)
    print('\n## Failing crates by number of plugins\n', file=f); [print(f'- `{c}`: {len(ps)} ({", ".join(ps)})', file=f) for c, ps in sorted(by.items(), key=lambda x: -len(x[1]))]
say('all done', f'{sum(v[0] == "ok" for v in verdict.values())} of {len(order)} ok', f'{work}/summary.md')
