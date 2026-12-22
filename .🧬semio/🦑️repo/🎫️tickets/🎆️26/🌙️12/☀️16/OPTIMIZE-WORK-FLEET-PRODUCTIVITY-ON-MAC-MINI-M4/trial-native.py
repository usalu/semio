"""🧪️ Trials the published native on one paused worker: saves its edits and rounds, adopts the code of the record from the fleet store with sync off, measures the start until the daemon runs, proves the running code, the absence of rebuild signs and that nothing was published while paused, and leaves sync off."""
import glob, json, os, re, subprocess, sys, time
S = '/private/tmp/claude-501/s/987926394926/scratchpad/'
HERE, V = os.path.dirname(os.path.abspath(__file__)), '/Users/Shared/semio-store/v1/origins/'
BUN = '/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
MESH = '/Users/ueli/Library/Application Support/semio/fleet/mesh/mesh.mjs'
o, DIGEST = sys.argv[1], sys.argv[2]
def say(*a): print(time.strftime('%H:%M:%S'), o, *a, flush=True)
def stop(*a): say('STOP, sync stays off:', *a); sys.exit(1)
def call(verb):
    r = subprocess.run([S + 'mc.sh', o, verb], capture_output=True, text=True, env={**os.environ, 'CAP': '9000000'})
    try: return json.loads(re.sub(r'[\x00-\x1f]', '', r.stdout))['answer'] or {}
    except (ValueError, KeyError): return {}
def boot(): return (call('status').get('result') or {}).get('boot') or {}
def events(since):
    out = []
    for p in glob.glob(V + o + '/segments/*.jsonl'):
        for l in open(p, errors='replace'):
            try: d = json.loads(l)
            except ValueError: continue
            if int(d['hlc'].split('-')[0]) > since and d.get('operation') != 'conflict': out.append(d)
    return out
if call('sync-off').get('ok') is not True: stop('sync-off refused')
subprocess.run(['python3', HERE + '/unpublished-refresh.py', o], timeout=900)
subprocess.run(['python3', HERE + '/save-lost.py', o], timeout=600)
b = boot(); old = (b.get('daemon') or {}).get('pid'); since = int(time.time() * 1000)
r = subprocess.run([BUN, MESH, 'call', o, 'adopt', DIGEST], capture_output=True, text=True, timeout=950)
say('adopt', r.stdout[:400].replace('\\"', '"'))
if '"staged"' not in r.stdout.replace('\\"', '"') and '"ok":true' not in r.stdout.replace('\\"', '"'): stop('the native was not staged')
start = time.time(); fresh = None
for _ in range(90):
    time.sleep(5); b = boot(); d = b.get('daemon') or {}; t = (b.get('facts') or {}).get('beat') or {}
    if d.get('alive') and d.get('pid') != old and t.get('pid') == d['pid'] and t.get('phase') == 'run': fresh = d; break
if fresh is None: stop('no running daemon after 450 s')
took = round(time.time() - start); time.sleep(60)
a = json.load(open(V + o + '/attest.json')); running = (a.get('daemonDigest') or '')[:12]
lines = next((f.get('tail') or [] for f in (call('log').get('result') or {}).get('files', []) if f['name'] == 'service'), [])[-40:]
bad = [l for l in lines if 'unreadable' in l or 'state-rebuilt' in l or 'corrupt' in l]
native = ((boot().get('native') or {}).get('sourceDigest') or '')[:12]
say('start took', took, 's; daemon', fresh['pid'], 'code', running, 'native', native, 'rebuild signs', len(bad), 'published while paused', len(events(since)))
if running != DIGEST[:12] or native != DIGEST[:12]: stop('the running code is not the trial native')
if bad: stop('state was not read cleanly', bad[:2])
if events(since): stop('published while paused')
say('TRIAL CLEAN (sync stays off)')
