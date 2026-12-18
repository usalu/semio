import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
cases = json.loads((root / '🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/🎯️focus-ack/🧪️tests/🧫️fixtures/🔣️cases.json').read_text(encoding='utf-8'))

def owner(a):
    return (a['activation'], a['instance'], a['guestLifetime'])

def permits(events, call):
    current, beginning, retired, seen = None, 0, set(), {}
    for i, e in enumerate(events):
        a = e.get('address', e.get('resolution', {}).get('address'))
        if e['kind'] == 'retire':
            retired.add(owner(a))
            if current is not None and owner(current) == owner(a): current = None
        elif e['kind'] == 'focus':
            scope = (*owner(a), a['surface'])
            n = int(a['viewSequence'])
            if owner(a) not in retired and n > seen.get(scope, -1):
                current, beginning, seen[scope] = a, i, n
    if current is None or current['window'] is None or current != call['address']: return False
    requested, resolved, installed, failed = False, None, None, False
    for e in events[beginning + 1:]:
        a = e.get('address', e.get('resolution', {}).get('address'))
        if a != current: continue
        if e['kind'] in ('failed', 'cancelled'): failed = True
        elif e['kind'] == 'request' and not failed: requested = True
        elif e['kind'] == 'resolved' and requested and not failed: resolved = e['resolution']
        elif e['kind'] == 'installed' and requested and not failed: installed = e['resolution']
    return requested and not failed and resolved is not None and resolved == installed and resolved['treeRevision'] == call['treeRevision']

for case in cases:
    for i, event in enumerate(case['events']):
        if event['kind'] == 'dispatch':
            assert permits(case['events'][:i], event) == event['allowed'], case['name']
print(f'PASS {len(cases)} focus acknowledgement causal vectors (independent Python history oracle)')

