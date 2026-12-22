"""🛑️ Keeps natives that are not from the announced install below the 30 healthy minutes of a promotion: for every named worker that runs a binary newer than the promoted one, restarts only its replica after 20 minutes of running that binary, and only while a record of that binary is in the store (a build without a record can never be promoted). Records of the store are never touched. Stops at a stop file."""
import glob, json, os, re, subprocess, sys, time
S, N = '/private/tmp/claude-501/s/987926394926/scratchpad/', '/Users/Shared/semio-store/v1/native/darwin-aarch64/'
def approved():
    try: extra = set(open(S + 'approved-sources.txt').read().split())
    except OSError: extra = set()
    return {'8c3af72fb2f5'} | extra
peers, known, last = sys.argv[1:], {}, {}
def call(o, verb):
    r = subprocess.run([S + 'mc.sh', o, verb], capture_output=True, text=True, env={**os.environ, 'CAP': '900000'})
    try: return json.loads(re.sub(r'[\x00-\x1f]', '', r.stdout))['answer'] or {}
    except (ValueError, KeyError): return {}
def say(*a): print(time.strftime('%H:%M:%S'), *a, flush=True)
def records():
    for p in glob.glob(N + '00*/native.json'):
        try: d = json.load(open(p))
        except (OSError, ValueError): continue
        yield p.split('/')[-2], d.get('sourceDigest', '')[:12], d.get('publisher'), os.path.exists(os.path.dirname(p) + '/promoted.json')
while not os.path.exists(S + 'promotion-hold.stop'):
    for name, source, publisher, promoted in records():
        if known.get(name) != promoted: known[name] = promoted; say('record', name[:24], source, 'by', publisher, 'PROMOTED' if promoted else 'not promoted')
    APPROVED = approved()
    watched = list(peers) + [p for _, s, p, _ in records() if s not in APPROVED and p not in peers and p not in ('g1-m21', 'g1-server')]
    for o in watched:
        b = (call(o, 'status').get('result') or {}).get('boot') or {}; n, d = b.get('native') or {}, b.get('daemon') or {}
        source, up = (n.get('sourceDigest') or '')[:12], d.get('ageMs')
        if not source or source in APPROVED or not d.get('alive') or up is None: continue
        running = time.time() - up / 1000 > (n.get('mtimeMs') or 0) / 1000
        if not running: continue
        published = {s for _, s, _, _ in records()}
        if source not in published:
            if last.get(o) != ('unpublished', d.get('pid')): last[o] = ('unpublished', d.get('pid')); say(o, 'runs', source, 'which has no record in the store: watched, not restarted')
            continue
        if up > 1_200_000:
            old = d.get('pid'); ok = call(o, 'restart-replica').get('ok'); fresh, at = None, time.time()
            while ok is True and time.time() - at < 240 and fresh is None:
                time.sleep(10); e = ((call(o, 'status').get('result') or {}).get('boot') or {}).get('daemon') or {}
                if e.get('alive') and e.get('pid') != old: fresh = e
            say(o, source, 'ran', round(up / 60000), 'min, restart', ok, 'new daemon ' + str(fresh['pid']) if fresh else 'NOT CONFIRMED, promotion possible from ' + time.strftime('%H:%M', time.localtime(time.time() - up / 1000 + 1800)))
        elif last.get(o) != d.get('pid'): last[o] = d.get('pid'); say(o, 'runs', source, 'for', round(up / 60000, 1), 'min')
    time.sleep(30)
say('stopped by file')
