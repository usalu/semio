import json, pathlib, subprocess, tempfile

here = pathlib.Path(__file__).parent
cases = json.loads((here / 'hold-gate-cases.json').read_text())['cases']
results = []


def attempt(hold, _ingress, store, pending, events):
    if hold != 'released':
        return 'held'
    store['events'].append('simulated-write')
    store['blobs'].append('simulated-blob')
    store['intents'].append('simulated-intent')
    pending.clear()
    events.append('simulated-event')
    return 'not-held'


for case in cases:
    store = {'events': ['peer-existing'], 'blobs': ['peer-blob'], 'intents': ['peer-intent']}
    pending = ['local-pending']
    before = json.dumps({'store': store, 'pending': pending}, sort_keys=True)
    events = []
    decision = attempt(case['hold'], case['ingress'], store, pending, events)
    assert decision == case['expected'], case['ingress']
    unchanged = json.dumps({'store': store, 'pending': pending}, sort_keys=True) == before
    assert unchanged
    assert events == []
    results.append({'decision': decision, 'storeUnchanged': unchanged, 'pendingUnchanged': pending == ['local-pending'], 'events': len(events)})
store = {'events': [], 'blobs': [], 'intents': []}
pending, events = ['local-pending'], []
assert attempt('released', 'publish-paths', store, pending, events) == 'not-held'
assert store['events'] and store['blobs'] and store['intents'] and not pending and events
with tempfile.TemporaryDirectory(dir=here / '🗑️generated') as temporary:
    output = pathlib.Path(temporary) / 'results.json'
    output.write_text(json.dumps(results))
    subprocess.run(['repo', 'tools', 'exec', '--light', 'node', '--', str(here / 'hold-gate-ajv.cjs'), str(here / 'hold-gate-cases.json'), str(output)], capture_output=True, text=True, check=True)
print(f'{len(cases)} simulated hold cases passed; zero simulated writes or events')
