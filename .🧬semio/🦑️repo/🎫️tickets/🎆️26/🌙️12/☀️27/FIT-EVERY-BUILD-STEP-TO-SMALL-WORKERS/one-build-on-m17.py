"""🏗️ One build of ours on g1-m17 in the turn given by remote-exec: waits until no other job of ours uses the way past the mark, starts through one-job-past-a-mark.py with the mark lifted 20 s after the command (word of remote-exec, 31 December, 05:26: the job needs about 53 s to arrive), then watches free disk, the memory level and foreign waiting calls there and asks the job to stop when a limit is reached. usage, from the checkout root: one-build-on-m17.py <log> -- <command with @MACHINE@…>"""
import json, os, signal, subprocess, sys, time
H = os.path.dirname(os.path.abspath(__file__)); R = os.path.join(H, '..', 'RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE'); B = '/Users/Shared/semio-store/v1/origins/g1-m17/'
cut = sys.argv.index('--'); log, command = sys.argv[1], sys.argv[cut + 1:]; say = lambda *w: print(time.strftime('%T'), *w, flush=True); load = lambda n: json.load(open(B + n))
def others(own):
    rows = [l.split(None, 2) for l in subprocess.run(['ps', '-axwwo', 'pid=,pgid=,command='], capture_output=True, text=True).stdout.splitlines()]
    return [r[0] for r in rows if len(r) == 3 and int(r[1]) != own and ' -I ' in r[2][:400] and any(n in r[2] for n in ('first-free.py', 'one-job-past-a-mark.py')) and 'zsh -c' not in r[2][:20]]
end = time.time() + 5400; told = 0
while True:
    busy = others(-1); w = load('waiters.json'); room = w['grantableMegabytes']; there = [r['id'][:8] for r in json.load(open('.cache/f/sidecars/build-scheduler.operations.json'))['operations'] if (r.get('worker') or {}).get('origin') == 'g1-m17']
    fresh = time.time() * 1000 - w['atMs'] < 120000; sync = str(load('activity.json')['startedMs']) == '1798222980050'
    if not sync: say('the sync process of g1-m17 is another one, nothing started'); sys.exit(3)
    if not busy and not there and fresh and w['count'] == 0 and room >= 3072: break
    if time.time() > end: say('no turn within 90 minutes, nothing started'); sys.exit(3)
    if time.time() - told > 300: say('waits; other jobs of ours', busy, there, 'waiting', w['count'], 'grantable', room); told = time.time()
    time.sleep(10)
child = subprocess.Popen([sys.executable, '-I', os.path.join(R, 'one-job-past-a-mark.py'), 'g1-m17', log, '--lift-after=20', '--', *[c.replace('@MACHINE@', 'g1-m17') for c in command]], start_new_session=True, env={**os.environ, 'SYNC_STARTED': '1798222980050'}, stdin=subprocess.DEVNULL); say('started', child.pid); asked = 0; bad = 0; least = 1e9
while child.poll() is None:
    time.sleep(10)
    try: host, memory, waits = load('host.json'), load('memory.json'), load('waiters.json')
    except (OSError, ValueError): continue
    disk = host['disk']['freeBytes'] / 2 ** 30; least = min(least, disk); now = time.time() * 1000
    foreign = [w for w in waits['longest'] if (w.get('request') or w).get('priority') != 'lent' and now - (w.get('arrivedAtMs') or now) > 120000]
    bad = bad + 1 if memory['level'] != 'calm' else 0
    why = f'disk {disk:.1f} GiB' if disk < 30 else 'memory ' + memory['level'] if bad >= 2 else f'{len(foreign)} foreign calls wait there' if foreign else None
    if why and time.time() - asked > 60:
        asked = time.time(); say('asks our job to stop:', why)
        for l in subprocess.run(['pgrep', '-g', str(child.pid), '-f', 'one-job-past-a-mark.py'], capture_output=True, text=True).stdout.split(): os.kill(int(l), signal.SIGINT)
say('ended with', child.returncode, '| least free disk on g1-m17', f'{least:.1f} GiB'); sys.exit(child.returncode)
