"""👀️ Follows one running job of ours on g1-m17 whose caller on the hub is gone, under the limits of remote-exec (30 GiB free disk, calm memory, no foreign call waiting for two minutes, a run time) and cancels it at the scheduler when one is reached. usage, from the checkout root: watch-job-on-m17.py <job id> <seconds>"""
import json, subprocess, sys, time
job, limit = sys.argv[1], float(sys.argv[2]); B = '/Users/Shared/semio-store/v1/origins/g1-m17/'; load = lambda n: json.load(open(B + n)); say = lambda *w: print(time.strftime('%T'), *w, flush=True)
def row(): return next((r for r in json.load(open('.cache/f/sidecars/build-scheduler.operations.json'))['operations'] if r['id'] == job), None)
bad = 0; peak = 0; least = 1e9; asked = 0; units = {}; gone = 0
while gone < 3:
    try:
        r = row(); gone = gone + 1 if r is None or r.get('stage') != 'EXECUTING' else 0
        if gone: time.sleep(4); continue
        disk = load('host.json')['disk']['freeBytes'] / 2 ** 30; memory = load('memory.json'); waits = load('waiters.json'); now = time.time() * 1000
        seen = max([g.get('observedMegabytes') or 0 for g in load('grants.json')['top'] if g['operation'] == 'remote-execution'] or [0])
    except (OSError, ValueError, KeyError): time.sleep(3); continue
    for a in memory.get('lastAlarms', []):
        if now - a['atMs'] < 1800e3 and (a.get('ceiling') or {}).get('unit'): units[a['ceiling']['unit']] = max(units.get(a['ceiling']['unit'], 0), a.get('megabytes') or 0)
    peak = max(peak, seen); least = min(least, disk); bad = bad + 1 if memory['level'] != 'calm' else 0; ran = r.get('runningMilliseconds', 0) / 1000
    foreign = [w for w in waits['longest'] if (w.get('request') or w).get('priority') != 'lent' and now - (w.get('arrivedAtMs') or now) > 120000]
    why = f'disk {disk:.1f} GiB' if disk < 30 else 'memory ' + memory['level'] if bad >= 2 else 'foreign calls wait' if foreign else 'run time' if ran > limit else None
    if why and time.time() - asked > 60:
        asked = time.time(); c = subprocess.run(['repo', '--language=en', 'remote-execution', 'cancel', job], capture_output=True, text=True, timeout=90); say('cancelled:', why, 'exit', c.returncode, (c.stdout + c.stderr)[-160:].strip())
    time.sleep(10)
say('job gone from g1-m17 | largest booked process group', peak, 'MB | least disk', f'{least:.1f} GiB | units the guard named', units)
