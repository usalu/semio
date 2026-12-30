"""🧪 Check witness field binding, order independence and fail-closed inputs."""

import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import sys
import time

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('witness', here / 'typed-witness.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
fixture = json.loads((here / 'typed-witness-fixture.json').read_text())
value = {'version': 1, 'snapshotSha256': fixture['sha256'], 'cursors': fixture['metadata']['cursors'], 'rows': fixture['rows']}
digest = lambda v: hashlib.sha256(module.encode(v)).hexdigest()
base = digest(value)
reordered = copy.deepcopy(value)
reordered['rows'] = dict(reversed(list(reordered['rows'].items())))
reordered['cursors'] = dict(reversed(list(reordered['cursors'].items())))
assert digest(reordered) == base
mutations = []
for path, field, replacement in [('test/🧬.txt', 'sha256', 'c'*64), ('test/🧬.txt', 'bytes', 8), ('test/🧬.txt', 'executable', False), ('test/🧬.txt', 'hlc', '1798339279670-000000-g1-a'), ('test/link', 'target', 'other')]:
    changed = copy.deepcopy(value); changed['rows'][path][field] = replacement; mutations.append(changed)
changed = copy.deepcopy(value); changed['snapshotSha256'] = 'd'*64; mutations.append(changed)
changed = copy.deepcopy(value); changed['cursors']['g1-a']['bytes'] += 1; mutations.append(changed)
changed = copy.deepcopy(value); changed['rows']['test/absent'] = {'operation':'delete','hlc':'1798339279671-000000-g1-a'}; mutations.append(changed)
for item in mutations: assert digest(item) != base
for bad in [dict(value, version=True), dict(value, snapshotSha256='bad'), dict(value, rows={'../x': None})]:
    try: module.encode(bad)
    except (ValueError, TypeError): pass
    else: raise AssertionError('invalid input accepted')
try: module.encode(value, time.monotonic() - 1)
except TimeoutError: pass
else: raise AssertionError('deadline ignored')
print('binding, ordering, invalid input and cancellation cases passed')
