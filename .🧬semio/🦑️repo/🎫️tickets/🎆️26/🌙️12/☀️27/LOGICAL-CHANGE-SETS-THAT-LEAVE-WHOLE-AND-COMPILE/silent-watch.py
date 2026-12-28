"""🔇️ Tells when a machine that sends stops being allowed to (publishGround in its published attest.json leaves `ok`), or when a silent one comes back. Reads the store only. Usage: python3 -I silent-watch.py [--minutes 900]"""
import glob, json, sys, time
STORE = '/Users/Shared/semio-store/v1/origins/*/attest.json'


def grounds():
    found = {}
    for path in glob.glob(STORE):
        try:
            record = json.load(open(path, encoding='utf8'))
        except (OSError, ValueError):
            continue
        found[path.split('/')[-2]] = record.get('publishGround')
    return found


minutes = int(sys.argv[sys.argv.index('--minutes') + 1]) if '--minutes' in sys.argv else 900
end, known, odd = time.time() + minutes * 60, grounds(), {}
print(time.strftime('%T'), 'silent now:', sorted(m for m, g in known.items() if g != 'ok'), flush=True)
while time.time() < end:
    time.sleep(45)
    changed = {m: g for m, g in grounds().items() if m in known and g != known[m]}
    told = [m for m in changed if odd.get(m) == changed[m]]
    for m in told:
        print(time.strftime('%T'), m, 'was', known[m], 'is', changed[m], flush=True)
    if told:
        sys.exit(1)
    odd = changed
