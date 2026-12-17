import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📣️notify/🧪️tests/🎟️admission.json'
owners = {'a': {}, 'b': {}}
leases = {}
closed = set()
for step in json.loads(fixture.read_text(encoding='utf-8'))['steps']:
    op = step['op']
    owner = step.get('owner')
    key = json.dumps(step.get('id'), separators=(',', ':'))
    name = step.get('lease')
    if op == 'admit':
        actual = owner not in closed and key not in owners[owner]
        if actual:
            owners[owner][key] = False
            leases[name] = (owner, key)
    elif op == 'cancel':
        actual = key in owners[owner]
        if actual:
            owners[owner][key] = True
    elif op == 'cancelled':
        admitted_owner, admitted_key = leases[name]
        actual = owners[admitted_owner].get(admitted_key, False)
    elif op == 'drop':
        admitted_owner, admitted_key = leases.pop(name)
        owners[admitted_owner].pop(admitted_key, None)
        continue
    elif op == 'close':
        closed.add(owner)
        owners[owner].clear()
        continue
    else:
        raise ValueError(op)
    assert actual == step['result'], step
print('admission fixture passed')
