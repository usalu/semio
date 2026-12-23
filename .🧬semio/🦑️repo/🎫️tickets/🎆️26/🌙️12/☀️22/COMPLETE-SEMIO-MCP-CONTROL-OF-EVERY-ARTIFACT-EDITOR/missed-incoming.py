"""📬️ Lists files whose newest published version never reached this machine, and with --apply <path part> writes those bytes where live still equals the version they were made from. python3 missed-incoming.py [--hours=n] [--apply <path part>]"""
import collections, glob, hashlib, json, os, sys, time
os.chdir('/Users/ueli/Documents/semio')
hours = float(next((a[8:] for a in sys.argv if a.startswith('--hours=')), 8))
part = sys.argv[sys.argv.index('--apply') + 1] if '--apply' in sys.argv else None
newest, known = {}, collections.defaultdict(set)
for name in glob.glob('/Volumes/semio-store/v1/origins/*/segments/**/*', recursive=True):
    if not os.path.isfile(name) or os.path.getmtime(name) < time.time() - hours * 3600: continue
    for line in open(name, 'rb').read().split(b'\n'):
        try: e = json.loads(line)
        except ValueError: continue
        p = e.get('path')
        if not p or '🎫️tickets' in p: continue
        known[p] |= {e.get('sha256'), e.get('base')}
        if p not in newest or e['hlc'] > newest[p]['hlc']: newest[p] = e
sha = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.isfile(p) else None
settled = (time.time() - 180) * 1000
states = collections.Counter()
for p, e in sorted(newest.items(), key=lambda i: i[1]['hlc']):
    here = sha(p); want = e.get('sha256')
    if e['operation'] != 'put' or here == want or int(e['hlc'].split('-')[0]) > settled: continue
    state = 'absent' if here is None else 'older published version' if here in known[p] else 'own content'
    states[state] += 1
    print(time.strftime('%d %H:%M:%S', time.localtime(int(e['hlc'].split('-')[0]) / 1000)), e['hlc'].split('-', 2)[2], state, p)
    if part and part in p and (here == e.get('base') or here in known[p]):
        blob = f'/Volumes/semio-store/v1/blobs/{want[:2]}/{want}'
        data = open(blob, 'rb').read() if os.path.exists(blob) else b''
        if hashlib.sha256(data).hexdigest() != want: print('   blob missing'); continue
        open(p + '.incoming', 'wb').write(data); os.replace(p + '.incoming', p); print('   applied')
print(dict(states))
