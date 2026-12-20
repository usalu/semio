"""⏸️ Renews the sync pause of one paused worker without a publishing moment: restarts its replica, flips the switch only while the new daemon still loads, then proves that nothing was published, the pause is fresh and no sampled file took content of the fleet, vanished or became unreadable; content the fleet never had can only come from a local author and is reported."""
import glob, json, os, subprocess, sys, time
S = '/private/tmp/claude-501/s/987926394926/scratchpad/'
KEEP = '/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/'
STORE = '/Users/Shared/semio-store/v1/origins/'
origin = sys.argv[1]
def call(verb, request=None):
    r = subprocess.run([S + 'mc.sh', origin, verb] + ([json.dumps(request, ensure_ascii=False)] if request else []), capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
    try: return json.loads(r.stdout)['answer']
    except (ValueError, KeyError): return {}
def facts(): return ((call('status').get('result') or {}).get('boot') or {})
def head(): return json.load(open(f'{STORE}{origin}/head.json'))
def stop(text): print('STOP', origin, text, flush=True); sys.exit(1)
tree = KEEP + 'tree/' + origin + '.json'
if not os.path.exists(tree): stop('whole tree not saved')
saved = json.load(open(tree))
if saved['unread']: stop(f"{len(saved['unread'])} folders unread")
rows = {f['path']: f['sha256'] for f in saved['files']}
first = KEEP + origin + '.json'
if os.path.exists(first): rows.update({f['path']: f['sha256'] for f in json.load(open(first)) if f['path'] not in rows})
paths = sorted(rows)
def digests():
    out = {}
    for i in range(0, len(paths), 24):
        for r in (call('read', {'paths': paths[i:i + 24]}).get('result') or {}).get('rows', []): out[r['path']] = r.get('sha256') or r.get('error')
    return out
before, files = head(), digests()
b = facts()
if (b.get('facts') or {}).get('sync', {}) is None or b['facts']['sync'].get('enabled') is not False: stop('not paused before the restart')
old = (b.get('daemon') or {}).get('pid')
print(origin, 'before: head', before['hlc'], 'files', len(files), 'daemon', old, flush=True)
if call('restart-replica').get('ok') is not True: stop('restart refused')
flipped = False
for _ in range(60):
    b = facts(); d, beat = b.get('daemon') or {}, (b.get('facts') or {}).get('beat') or {}
    if d.get('pid') and d['pid'] != old and d.get('alive'):
        if beat.get('pid') == d['pid'] and beat.get('phase') == 'run': stop('daemon already runs, switch not touched')
        started = time.time(); on = call('sync-on'); off = {}
        while off.get('ok') is not True: off = call('sync-off')
        b2 = facts(); beat = (b2.get('facts') or {}).get('beat') or {}
        print(origin, 'switch', (on.get('result') or {}).get('was'), '->', (off.get('result') or {}).get('was'), 'gap s', round(time.time() - started, 1), 'phase after', beat.get('phase') if beat.get('pid') == d['pid'] else 'no beat yet', flush=True)
        flipped = True; break
    time.sleep(1)
if not flipped: stop('no new daemon seen')
for _ in range(60):
    b = facts(); beat = (b.get('facts') or {}).get('beat') or {}
    if beat.get('phase') == 'run' and beat.get('pid') == (b.get('daemon') or {}).get('pid') and beat.get('turns', 0) > 2: break
    time.sleep(10)
time.sleep(60)
after, now, sync = head(), digests(), facts()['facts']['sync']
moved = [p for p in paths if files.get(p) != now.get(p)]
lines = ''.join(open(s, errors='replace').read() for s in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'))
fleet = lambda sha: len(sha or '') != 64 or sha in lines or os.path.exists(f'/Users/Shared/semio-store/v1/blobs/{sha[:2]}/{sha}')
changed = [p for p in moved if fleet(now.get(p))]
print(origin, 'edited by a local author during the restart (content unknown to the fleet):', len(moved) - len(changed), flush=True)
differs = [p for p in paths if now.get(p) != rows[p]]
print(origin, 'published nothing:', after['hlc'] == before['hlc'], '| pause', sync, '| files changed by the restart:', len(changed), '| differ from the saved copy:', len(differs), flush=True)
for p in (changed + differs)[:8]: print('   ', p[-110:], flush=True)
if after['hlc'] != before['hlc'] or sync.get('enabled') is not False or sync.get('ageMs', 1e12) > 1_200_000 or changed: stop('a condition failed')
print('OK', origin, time.strftime('%H:%M:%S'), flush=True)
