#!/usr/bin/env python3
"""⏸️ One seven-edit cold load whose OWN gateway process is stopped once, when the load has reached <at> units, for <seconds>:
paused.py <out name> <at> <seconds>. Wall clocks and deadlines see the pause, no other process is touched."""
import os, re, signal, subprocess, sys, time

T = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
N = '/Users/ueli/Documents/semio/.cache/native-mcp'
name, at, seconds = sys.argv[1], int(sys.argv[2]), float(sys.argv[3])
out = f'{T}/🗑️generated/measure/paused/{name}'
gateway = f'{N}/gateway-final-trace-2'
env = dict(os.environ, SEMIO_LOAD_TRACE='1', SOAK_MODELS=f'{N}/local-models-trace/note/location.local-test.json', SOAK_CATALOG=f'{N}/sets/2/catalog')
load = subprocess.Popen(['node', f'{T}/load-series/open.mjs', f'{T}/🗑️generated/measure/final-trace/cut7', out, gateway], env=env, stdout=subprocess.PIPE, text=True)
paused, seen = False, (0, '')
while load.poll() is None:
    time.sleep(0.5)
    try:
        log = open(f'{out}/server.log', errors='replace').read()
    except OSError:
        continue
    found = re.findall(r'poll (\d+) at [\d.]+s: (\w+) (\d+)/(\d+)', log)
    if not found or paused or int(found[-1][2]) < at:
        continue
    pids = [line.split()[0] for line in subprocess.run(['ps', '-axww', '-o', 'pid=,command='], capture_output=True, text=True).stdout.splitlines() if f'{out}/space' in line and gateway in line and ' stdio ' in line]
    if len(pids) != 1:
        sys.exit(f'expected one own gateway, found {pids}')
    print(f'pause {seconds}s at poll {found[-1][0]} {found[-1][1]} {found[-1][2]}/{found[-1][3]} pid {pids[0]}', flush=True)
    os.kill(int(pids[0]), signal.SIGSTOP)
    try:
        time.sleep(seconds)
    finally:
        os.kill(int(pids[0]), signal.SIGCONT)
    paused = True
answer = next((line for line in load.stdout.read().splitlines() if line.startswith('history_get')), 'no answer')
log = open(f'{out}/server.log', errors='replace').read()
last = re.findall(r'poll \d+ at [\d.]+s: \w+ \d+/\d+', log)
print(name, 'paused' if paused else 'NOT PAUSED', answer[:2500], '| last', last[-1] if last else '-')
