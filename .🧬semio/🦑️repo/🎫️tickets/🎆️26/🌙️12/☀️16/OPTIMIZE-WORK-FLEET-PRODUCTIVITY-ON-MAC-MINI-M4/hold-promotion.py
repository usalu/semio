"""🛑️ Keeps one unfinished native of a paused worker from being promoted: restarts only that worker's replica before 30 minutes of healthy running, with the sync switch off throughout, until a stop file exists."""
import json, os, re, subprocess, sys, time
S = '/private/tmp/claude-501/s/987926394926/scratchpad/'
origin, record, first = sys.argv[1], sys.argv[2], sys.argv[3]
marker = f'/Users/Shared/semio-store/v1/native/darwin-aarch64/{record}/promoted.json'
def call(verb):
    r = subprocess.run([S + 'mc.sh', origin, verb], capture_output=True, text=True, env={**os.environ, 'CAP': '900000'})
    try: return json.loads(re.sub(r'[\x00-\x1f]', '', r.stdout))['answer']
    except (ValueError, KeyError, TypeError): return {}
while time.strftime('%H%M') < first:
    if os.path.exists(marker): print('PROMOTED before the first restart', flush=True); sys.exit(1)
    time.sleep(10)
last, failures, seen = 0, 0, False
def boot(): return (call('status').get('result') or {}).get('boot') or {}
def age(b): return ((b.get('daemon') or {}).get('ageMs')) if (b.get('daemon') or {}).get('alive') else None
def refresh(): subprocess.run(['python3', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'unpublished-refresh.py'), origin], timeout=300)
while not os.path.exists(S + 'promotion-hold.stop'):
    if os.path.exists(marker): print(time.strftime('%H:%M:%S'), 'PROMOTED', record, flush=True); sys.exit(1)
    b = boot(); sync = (b.get('facts') or {}).get('sync') or {}
    if age(b) is not None and not seen: seen = True; print(time.strftime('%H:%M:%S'), origin, 'DAEMON RUNS, up min', round(age(b) / 60000, 1), flush=True)
    if age(b) is None: seen = False
    if (age(b) or 0) > 1_200_000:
        if sync.get('enabled') is not False: print(time.strftime('%H:%M:%S'), origin, 'sync is not off, NOT restarted', sync, flush=True); time.sleep(20); continue
        refresh(); old, at, fresh = (b.get('daemon') or {}).get('pid'), time.time(), None
        ok = call('restart-replica').get('ok')
        while ok is True and time.time() - at < 300 and fresh is None:
            time.sleep(10); n = boot(); d = n.get('daemon') or {}
            if d.get('alive') and d.get('pid') != old and (d.get('ageMs') or 1e12) < (time.time() - at) * 1000 + 5000: fresh = d
        if fresh: last, failures = time.time() - fresh['ageMs'] / 1000, 0; refresh()
        else: failures += 1
        print(time.strftime('%H:%M:%S'), origin, 'restart', ok, 'old pid', old, 'NEW DAEMON ' + str(fresh['pid']) + ' up s ' + str(round(fresh['ageMs'] / 1000)) if fresh else f'NOT CONFIRMED, failure {failures}', 'next possible promotion', time.strftime('%H:%M', time.localtime(last + 1800)) if last else '30 min after the start of the old daemon', flush=True)
        if not fresh: time.sleep(60)
    time.sleep(50)
print('stopped by file', flush=True)
