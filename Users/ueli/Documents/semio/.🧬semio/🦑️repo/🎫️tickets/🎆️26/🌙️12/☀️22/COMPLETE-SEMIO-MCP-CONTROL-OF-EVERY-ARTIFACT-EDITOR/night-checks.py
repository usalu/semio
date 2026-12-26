"""🌙️ Runs the check requests for the second plugin build in turn with the plugin build: one after every second finished plugin; names that begin with 00 take the next free turn.
night-checks.py; requests: 🗑️generated/editors/check-later/*.json by name; results: night-checks.txt beside them; "minutes" in a request replaces the limit of 40; waits for new requests when all are through; under 18 GiB it first removes unused units (prune-night.py), and a check stopped for want of room is run again; logs: night-<name>.log"""
import json, os, re, shutil, subprocess, sys, time
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(T + '/../../../../../../..'); os.chdir(ROOT)
E = T + '/🗑️generated/editors'; Q = E + '/check-later'; OUT = E + '/night-checks.txt'; C = ROOT + '/.cache/native-mcp'
done = lambda: len(re.findall(r'^\S+ \d+/\d+ ', open(E + '/wave-status.txt', encoding='utf8').read(), re.M))
def say(text): open(OUT, 'a', encoding='utf8').write(time.strftime('%T ') + text + '\n')
def free(): return shutil.disk_usage('/System/Volumes/Data').free / 2**30
seen = done() - 2; told = False
MANIFESTS = ['Cargo.toml', '🧰️framework/Cargo.toml', '🌎️hub/Cargo.toml']
while True:
    left = sorted(n for n in os.listdir(Q) if n.endswith('.json'))
    if not left: time.sleep(30); continue
    running = subprocess.run(['pgrep', '-f', '^caffeinate -is sh'], capture_output=True).stdout
    urgent = left[0].startswith('00')
    if running and (free() < 18 or not urgent and done() < seen + 2): time.sleep(30); continue
    if free() < 18:
        subprocess.run(['sh', T + '/native-cargo.sh', '--hold', 'python3', T + '/prune-night.py', '1.5', '--apply'], stdout=open(E + '/prune-night.log', 'a'), stderr=subprocess.STDOUT, env={**os.environ, 'NATIVE_FIRST': '1', 'NATIVE_NEXT': '1'})
        if free() < 18:
            if not told: say(f'waits: {free():.0f} GiB free, 18 needed'); told = True
            time.sleep(300); continue
    told = False
    name = left[0]; r = json.load(open(f'{Q}/{name}', encoding='utf8')); log = f'{E}/night-{name[:-5]}.log'; began = time.time(); limit = r.get('minutes', 40)
    a = ['sh', T + '/native-cargo.sh', r['action'], '--offline', '--keep-going' if r['action'] == 'check' else '--no-fail-fast', '--manifest-path', r['manifest']]
    if r.get('target'): a += ['--target', r['target']]
    for p in r['packages']: a += ['-p', p]
    a += ['--target-dir', C + '/t/night', '--config', f'build.build-dir="{C}/b/night"'] + (['--', r['filter']] if r.get('filter') else [])
    say(f'{name}: waits for its turn')
    child = subprocess.Popen(a, stdout=open(log, 'w'), stderr=subprocess.STDOUT, start_new_session=True, env={**os.environ, 'NATIVE_FIRST': '1', 'NATIVE_NEXT': '1' if urgent else '2', 'NATIVE_MEMORY': '2600', 'NATIVE_SOURCE': r['source']})
    worked = why = None
    while child.poll() is None:
        if not urgent and not open(log, encoding='utf8', errors='replace').read() and any(n.startswith('00') and n.endswith('.json') for n in os.listdir(Q)): os.killpg(child.pid, 15); child.wait(); why = 'an urgent check goes first'; break
        time.sleep(10); d = open(log, encoding='utf8', errors='replace').read()
        if not worked and re.search(r'^\s*(Compiling|Checking|Finished|Running)\b', d, re.M): worked = time.time()
        why = why or (f'{limit} minutes are over' if worked and time.time() - worked > limit * 60 else 'less than 14 GiB free' if free() < 14 else None)
        if why: os.killpg(child.pid, 15); child.wait(); break
    d = open(log, encoding='utf8', errors='replace').read(); ran = sum(map(int, re.findall(r'^test result: \w+\. (\d+) passed', d, re.M))); red = re.findall(r'^test (\S+) \.\.\. FAILED', d, re.M); broken = sorted(set(re.findall(r'could not compile `([^`]+)`', d)))
    say(f"{name}: {'STOPPED ' + why if why else 'exit ' + str(child.returncode)} | {round((time.time() - began) / 60)} min | tests passed {ran}, failed {len(red)} {' '.join(red)[:300]} | does not compile: {' '.join(broken) or '-'} | {free():.0f} GiB free")
    if 'is not a member of the workspace' in d:
        tried = r.setdefault('tried', []); tried.append(r['manifest']); other = [m for m in MANIFESTS if m not in tried]
        if other: r['manifest'] = other[0]; json.dump(r, open(f'{Q}/{name}', 'w', encoding='utf8'), ensure_ascii=False); say(f'{name}: again with {other[0]}'); continue
    if not why or not re.search('GiB|urgent', why): os.replace(f'{Q}/{name}', f'{Q}/{name}.{"stopped" if why else "done"}'); seen = done()
