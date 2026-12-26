#!/usr/bin/env python3
"""🩺️ Remote check of the FEM 3D editor and the FEM component from the patched clone: python3 check.py <source folder> [package,…]
Retries until a worker has really run it; output and cargo.log below 🗑️generated/fem-draw-solid/<time>."""
import json, os, re, subprocess, sys, time
os.chdir('/Users/ueli/Documents/semio'); T = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
action = next((a[9:] for a in sys.argv if a.startswith('--action=')), 'check'); extra = [a for a in sys.argv if a.startswith('--filter=')]
workspace = next((a[12:] for a in sys.argv if a.startswith('--workspace=')), '🌎️hub')
sys.argv = [a for a in sys.argv if not a.startswith('--')]
source = sys.argv[1] if re.fullmatch(r'[0-9a-f]{64}', sys.argv[1]) else os.path.abspath(sys.argv[1]); packages = sys.argv[2] if len(sys.argv) > 2 else 'semio-s-artifact-fem-3d-editor,semio-hub-fem-component'
RAN = re.compile(r'^(?:error(?:\[|:)|warning:|\s+(?:Checking|Compiling|Finished) )|^test result|^running ', re.M)
rest, turn = {}, 0
def choose():
    """🥇️ The darwin worker with the most free memory that did not just refuse, free ones first; every fourth turn any."""
    if turn == 0: return 'g1-m02'
    if turn % 4 == 3: return 'any'
    try: hosts = json.loads(subprocess.run(['repo', 'fleet', 'status', '--section=hosts', '--json', '--language=en'], capture_output=True, text=True, timeout=40, stdin=subprocess.DEVNULL).stdout)['workers']
    except (ValueError, KeyError, subprocess.TimeoutExpired): return 'any'
    own = json.load(open('.cache/f/machine.json'))['originId']
    ready = [h for h in hosts if h.get('platform') == 'darwin' and h.get('state') in ('free', 'busy') and h['origin'] != own and rest.get(h['origin'], 0) < time.time()]
    ready.sort(key=lambda h: (h['state'] != 'free', -((h.get('memory') or {}).get('availableMegabytes') or 0)))
    return ready[0]['origin'] if ready else 'any'
while True:
    worker = choose(); turn += 1
    out = f'{T}/🗑️generated/fem-draw-solid/{time.strftime("%H%M%S")}'; os.makedirs(out, exist_ok=True)
    command = ['repo', 'fleet', 'run', '--on', worker, '--language=en', 'cargo', 'carried', '--platform=darwin-arm64', f'--source={source}', f'--action={action}', '--configuration=prototype', *(['--target=wasm32-wasip2'] if action == 'check' else extra), f'--packages={packages}', f'--output={out}', '--lib', workspace]
    with open(f'{out}/output.log', 'w') as log:
        code = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL).returncode
    text = open(f'{out}/output.log', encoding='utf8', errors='replace').read()
    cargo = next((f'{a}/{n}' for a, _, names in os.walk(out) for n in names if n == 'cargo.log'), None)
    if cargo: text += '\n' + open(cargo, encoding='utf8', errors='replace').read()
    if code == 0 or RAN.search(text): break
    if 'lacks or changed the blob' in text: source = os.path.abspath(sys.argv[1])
    elif (sent := re.search(r'name it again with --source=([0-9a-f]{64})', text)): source = sent[1]
    print(time.strftime('%H:%M:%S'), 'refused', worker, ([l for l in text.splitlines() if l.strip() and not l.startswith('Run ')] or [''])[-1][:240], flush=True)
    rest[worker] = time.time() + 150
    time.sleep(2)
print(time.strftime('%H:%M:%S'), 'exit', code, worker, out, flush=True)
print('\n\n'.join(re.findall(r'^error(?:\[E\d+\])?: .*(?:\n(?!error|warning).*){0,14}', text, re.M))[:30000])
print('\n'.join(l for l in text.splitlines() if re.search(r'could not compile|Finished', l)))
