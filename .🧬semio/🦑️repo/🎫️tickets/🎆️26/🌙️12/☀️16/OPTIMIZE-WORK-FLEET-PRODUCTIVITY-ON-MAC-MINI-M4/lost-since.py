"""🧺️ Lists the rounds a peer moved into lost/ since a time (epoch milliseconds): path, reason and whether the bytes are in the journal. Read-only on the peer."""
import base64, glob, json, os, re, subprocess, sys, urllib.parse
CALL = '/private/tmp/claude-501/s/987926394926/scratchpad/mc.sh'
def call(o, verb, request):
    r = subprocess.run([CALL, o, verb, json.dumps(request, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
    try:
        a = json.loads(r.stdout)['answer']
        return a.get('result') or {'refused': json.dumps(a)[:300]}
    except (ValueError, KeyError, TypeError):
        return {'refused': (r.stdout + r.stderr)[:300]}
since, origins = int(sys.argv[1]), sys.argv[2:]
known = set(); digest = re.compile(r'"sha256":\s*"([0-9a-f]{64})"')
for p in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(p, errors='replace'):
        known.update(digest.findall(l))
for o in origins:
    top = call(o, 'listing', {'dirs': ['.cache/f/lost']})
    names = [e[0] for r in top.get('rows', []) for e in (r.get('entries') or []) if re.match(r'\d{13}-', e[0]) and int(e[0][:13]) >= since]
    print('##', o, 'rounds since', len(names), top.get('refused', ''))
    for i in range(0, len(names), 24):
        res = call(o, 'read', {'paths': [f'.cache/f/lost/{n}/.lost.json' for n in names[i:i + 24]]})
        if res.get('refused'):
            print('  read', res['refused']); break
        for row in res.get('rows', []):
            if row.get('base64'):
                print('  ', base64.b64decode(row['base64']).decode(errors='replace')[:330].replace('\n', ' '))
