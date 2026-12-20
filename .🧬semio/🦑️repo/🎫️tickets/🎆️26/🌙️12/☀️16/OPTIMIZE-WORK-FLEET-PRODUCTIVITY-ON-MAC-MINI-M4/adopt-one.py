"""📦️ Gives one worker the sealed copy with boot program 57 and mesh gate 37 from a scratch store and proves the result: files saved before, gate verbs, a second restart, what it published and whether it still applies changes. Stops at the first failure."""
import datetime, glob, json, os, re, subprocess, sys, time
S = '/private/tmp/claude-501/s/987926394926/scratchpad/'
HERE, K, V = os.path.dirname(os.path.abspath(__file__)), '/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/', '/Users/Shared/semio-store/v1/origins/'
BUN = '/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
MESH = '/Users/ueli/Library/Application Support/semio/fleet/mesh/mesh.mjs'
DIGEST = os.listdir(S + 'store57/v1/bootstrap/code')[0]
o = sys.argv[1]
def say(*a): print(time.strftime('%H:%M:%S'), o, *a, flush=True)
def stop(*a): say('STOP', *a); sys.exit(1)
def call(verb, request=None):
    r = subprocess.run([S + 'mc.sh', o, verb] + ([json.dumps(request, ensure_ascii=False)] if request is not None else []), capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
    try: return json.loads(re.sub(r'[\x00-\x1f]', '', r.stdout))['answer'] or {}
    except (ValueError, KeyError): return {}
def status(): return call('status').get('result') or {}
def events(since):
    out = []
    for p in glob.glob(V + o + '/segments/*.jsonl'):
        for l in open(p, errors='replace'):
            try: d = json.loads(l)
            except ValueError: continue
            if int(d['hlc'].split('-')[0]) > since: out.append(d)
    return out
def up(after, old):
    end = time.time() + 900
    while time.time() < end:
        s = status(); d = (s.get('boot') or {}).get('daemon') or {}; beat = ((s.get('boot') or {}).get('facts') or {}).get('beat') or {}
        if d.get('alive') and d.get('pid') != old and beat.get('pid') == d['pid'] and beat.get('phase') == 'run': return s
        time.sleep(10)
    stop('no running daemon 15 min after', after)
def verbs():
    bad = []
    checks = {'status': None, 'log': None, 'listing': {'dirs': ['']}, 'read': {'paths': ['CLAUDE.md']}, 'lost': {'op': 'list', 'limit': 1}, 'sync-off': None, 'sync-on': None}
    for verb, request in checks.items():
        a = call(verb, request)
        if a.get('ok') is not True: bad.append((verb, str(a)[:200]))
    r = subprocess.run([BUN, MESH, 'call', o, 'adopt', '0' * 64], capture_output=True, text=True, timeout=120).stdout
    if 'verb-unknown' in r: bad.append(('adopt', r[:200]))
    return bad
if not os.path.exists(K + 'tree/' + o + '.json'): stop('whole tree not saved')
if json.load(open(K + 'tree/' + o + '.json'))['unread']: stop('tree has unread folders')
before = status(); old = ((before.get('boot') or {}).get('daemon') or {}).get('pid')
if 'launcher/bin/repo' not in json.dumps((before.get('boot') or {}).get('shim')): stop('does not start through the launcher')
subprocess.run(['python3', HERE + '/unpublished-refresh.py', o], check=True, timeout=600)
say('before: boot', before.get('bootVersion'), 'daemon', old, 'free GiB', round(before['diskFreeBytes'] / 2**30, 1), 'lost rounds', (before['boot']['facts'].get('lost') or {}).get('rounds'))
since = int(time.time() * 1000)
resumed = len(sys.argv) > 2 and before.get('bootVersion') == 57
if resumed: since, old = int(sys.argv[2]), int(sys.argv[3])
r = subprocess.CompletedProcess([], 0, open(sys.argv[4]).read(), '') if resumed else subprocess.run([BUN, MESH, 'call', o, 'adopt', DIGEST, '--store=' + S + 'store57'], capture_output=True, text=True, timeout=950)
say('adopt answer', r.stdout[:900], r.stderr[:200])
text = r.stdout.replace('\\"', '"')
if '"action":"installed"' not in text: stop('boot program not installed')
if '"gate":{"action":"refreshed"' not in text and not ('"gate":{"action":"current"' in text and call('lost', {'op': 'list', 'limit': 1}).get('ok') is True): stop('gate neither refreshed nor already current')
s = up('adopt', old); pid = s['boot']['daemon']['pid']
say('back: boot', s.get('bootVersion'), 'daemon', pid, 'native', (s['boot'].get('native') or {}).get('sourceDigest', '')[:12], 'engine native', s['boot']['daemon'].get('native'))
if s.get('bootVersion') != 57 and s['boot']['state'].get('bootVersion') != 57: stop('boot version is not 57')
bad = verbs()
if bad: stop('verbs failed', bad)
say('all verbs answer')
if call('restart-replica').get('ok') is not True: stop('second restart refused')
s = up('second restart', pid); bad = verbs()
if bad: stop('verbs failed after the second restart', bad)
say('second restart fine, all verbs answer')
time.sleep(240)
s = status(); sent = events(since); sync = s['boot']['facts'].get('sync')
blind = [e for e in sent if e['operation'] == 'put' and not e.get('base')]
say('published since the start', len(sent), 'without a base', len(blind), 'deletes', sum(e['operation'] != 'put' for e in sent), 'sync', sync, 'daemon alive', s['boot']['daemon'].get('alive'), 'lost rounds', (s['boot']['facts'].get('lost') or {}).get('rounds'), 'free GiB', round(s['diskFreeBytes'] / 2**30, 1))
for e in sent[:20]: say('  ', e['operation'], (e.get('base') or 'null')[:10], '->', (e.get('sha256') or '-')[:10], e['path'][-100:])
if sync is not None and sync.get('enabled') is False: stop('sync is off')
a, b = [((x.get('boot') or {}).get('facts') or {}) for x in (before, s)]
say('apply check: status before', json.dumps(a.get('status')), 'after', json.dumps(b.get('status')))
say('DONE, judge the published list by hand')
