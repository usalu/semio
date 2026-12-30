"""🧪 Exercise pure held-recovery decisions without any live I/O."""
import copy
import importlib.util
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('receive_admission',here/'receive-admission.py')
gate = importlib.util.module_from_spec(spec); spec.loader.exec_module(gate)
fixture = json.loads((here/'receive-admission-cases.json').read_text())
for case in fixture['cases']:
    data = copy.deepcopy(fixture['baseline'])
    for edit in case['changes']:
        parts = edit['path'].split('/')[1:]; target = data
        for key in parts[:-1]: target = target[int(key)] if type(target) is list else target[key]
        key = parts[-1]; target[int(key) if type(target) is list else key] = edit['value']
    unchanged = copy.deepcopy(data)
    actual = gate.decide(data['request'],data['protectedPaths'],data['expectedProtectedCount'])
    if actual != {'decision':case['decision'],'reason':case['reason']} or data != unchanged: raise AssertionError(case['name'])
protected = [f'private/item-{i}' for i in range(905)]+['docs/guide.txt']
if gate.decide(fixture['baseline']['request'],protected,906) != {'decision':'defer','reason':'protected-path'}: raise AssertionError('last protected path ignored')
protected[-1] = 'private/last'
if gate.decide(fixture['baseline']['request'],protected,906) != {'decision':'stage-only','reason':'facts-match'}: raise AssertionError('unrelated protected path')
print(f"{len(fixture['cases'])} neutral cases and 906 protected-path checks passed; no apply authority")
