"""↩️ Puts the approved native b39454b6 (sources 8c3af72fb2f5) back on one worker through the mesh verb adopt of its sealed copy: pauses sync first, saves the worker's edits and rounds, checks the queue, adopts, proves that the approved binary runs and read its state, and switches sync on only when nothing unexpected would be published. Stops at the first failure and leaves sync off."""
import glob, json, os, re, subprocess, sys, time
S = '/private/tmp/claude-501/s/987926394926/scratchpad/'
HERE, V = os.path.dirname(os.path.abspath(__file__)), '/Users/Shared/semio-store/v1/origins/'
BUN = '/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
MESH = '/Users/ueli/Library/Application Support/semio/fleet/mesh/mesh.mjs'
DIGEST, BINARY = '8c3af72fb2f5f6ef410463117b620f0206767c38b6978132433497c21094fdf6', 'b39454b64376'
o = sys.argv[1]
def say(*a): print(time.strftime('%H:%M:%S'), o, *a, flush=True)
def stop(*a): say('STOP, sync stays off:', *a); sys.exit(1)
def call(verb, request=None):
    r = subprocess.run([S + 'mc.sh', o, verb] + ([json.dumps(request)] if request is not None else []), capture_output=True, text=True, env={**os.environ, 'CAP': '9000000'})
    try: return json.loads(re.sub(r'[\x00-\x1f]', '', r.stdout))['answer'] or {}
    except (ValueError, KeyError): return {}
def boot(): return (call('status').get('result') or {}).get('boot') or {}
def attest(): return json.load(open(V + o + '/attest.json'))
def events(since):
    out = []
    for p in glob.glob(V + o + '/segments/*.jsonl'):
        for l in open(p, errors='replace'):
            try: d = json.loads(l)
            except ValueError: continue
            if int(d['hlc'].split('-')[0]) > since: out.append(d)
    return out
def service(): return next((f.get('tail') or [] for f in (call('log').get('result') or {}).get('files', []) if f['name'] == 'service'), [])
b = boot()
if glob.glob(V + o + '/ready-log-repo-mcp.txt') and 'publishes no native' not in open(glob.glob(V + o + '/ready-log-repo-mcp.txt')[0], errors='replace').read() and 'keeps the native daemon' not in open(glob.glob(V + o + '/ready-log-repo-mcp.txt')[0], errors='replace').read():
    gate = subprocess.run([S + 'mc.sh', o, 'read', json.dumps({'paths': ['🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🟦️.ts']}, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, 'CAP': '9000000'}).stdout
    if 'nativeReleaseOriginV1' not in __import__('base64').b64decode((re.search(r'"base64":"([^"]+)"', gate) or [None, ''])[1] or '').decode(errors='replace'): stop('the worker does not have the release gate of 20:41 yet')
ready = json.load(open(V + o + '/ready.json')) if os.path.exists(V + o + '/ready.json') else {}
if ready.get('state') == 'running' and ready.get('stage') in ('repo-mcp', 'native'): stop('an install runs on the worker (stage ' + str(ready.get('stage')) + '); it could stage its own build again')
if call('sync-off').get('ok') is not True: stop('sync-off refused')
subprocess.run(['python3', HERE + '/unpublished-refresh.py', o], timeout=600)
subprocess.run(['python3', HERE + '/save-lost.py', o], timeout=600)
a = attest(); q = a.get('queue') or {}
say('queue before (incoming changes to apply, not edits to publish)', {k: (len(v) if isinstance(v, list) else v) for k, v in (q.items() if isinstance(q, dict) else [])})
since, old = int(time.time() * 1000), (b.get('daemon') or {}).get('pid')
r = subprocess.run([BUN, MESH, 'call', o, 'adopt', DIGEST, '--store=' + S + 'store57b'], capture_output=True, text=True, timeout=950)
say('adopt', r.stdout[:600].replace('\\"', '"'))
if '"staged"' not in r.stdout.replace('\\"', '"'): stop('the approved native was not staged')
fresh = None
for _ in range(60):
    time.sleep(10); b = boot(); d = b.get('daemon') or {}; t = (b.get('facts') or {}).get('beat') or {}
    if d.get('alive') and d.get('pid') != old and t.get('pid') == d['pid'] and t.get('phase') == 'run': fresh = d; break
if fresh is None: stop('no running daemon after 10 minutes')
time.sleep(60); a = attest(); lines = service()[-40:]
running = (a.get('daemonDigest') or '')[:12]; bad = [l for l in lines if 'unreadable' in l or 'state-rebuilt' in l or 'corrupt' in l]
say('daemon', fresh['pid'], 'runs code', running, 'files', a.get('files'), 'queue', a.get('queue'), 'rebuild signs', len(bad))
if running != DIGEST[:12]: stop('the running code is not the approved one')
if bad: stop('state was not read cleanly', bad[:2])
sent = [e for e in events(since) if e.get('operation') != 'conflict']
if sent: stop('published while paused', len(sent))
if call('sync-on').get('ok') is not True: stop('sync-on refused')
time.sleep(180)
sent = events(since); fresh_paths = {e['path'] for e in sent}; known = set()
for p in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(p, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        if d.get('path') in fresh_paths and int(d['hlc'].split('-')[0]) <= since: known.add(d['path'])
blind = [e for e in sent if e.get('operation') == 'put' and not e.get('base') and e['path'] in known]
say('after sync on: events', len(sent), 'puts without a base over a known path', len(blind), 'first puts of new files', sum(e.get('operation') == 'put' and not e.get('base') and e['path'] not in known for e in sent), 'conflicts', sum(e.get('operation') == 'conflict' for e in sent))
for e in sent[:12]: say('   ', e.get('operation'), (e.get('base') or 'null')[:10], (e.get('sha256') or '-')[:10], e.get('path', '')[-90:])
if blind or len(sent) > 50:
    call('sync-off'); stop('unexpected publishing, paused again')
say('DONE')
