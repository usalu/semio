"""🧪 Exercise every neutral conflict classification without touching live data."""
import copy
import importlib.util
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('conflict_classifier',here/'conflict-classifier.py')
classifier = importlib.util.module_from_spec(spec); spec.loader.exec_module(classifier)
fixture = json.loads((here/'conflict-classifier-cases.json').read_text())
fields = classifier.FIELDS
for case in fixture['cases']:
    row = {field:copy.deepcopy(fixture['states'][name]) for field,name in zip(fields,case['values'])}
    unchanged = copy.deepcopy(row)
    try: result = classifier.classify(row)
    except ValueError:
        if case['valid']: raise
        continue
    if not case['valid']: raise AssertionError(case['name'])
    if row != unchanged or len(result['comparisons']) != 6 or result['snapshotObservation'] != 'historical-unverified' or result['defer'] is not True: raise AssertionError(case['name'])
    for label,expected in (('same',case['same']),('both-null',case['bothNull'])):
        actual = [r['left']+'|'+r['right'] for r in result['comparisons'] if r['result'] == label]
        if actual != expected: raise AssertionError(case['name']+' '+label)
    for field in fields:
        if result['kinds'][field] != ('null' if row[field] is None else row[field]['operation']): raise AssertionError(case['name']+' '+field)
row = {name:None for name in fields}
paths = {f'synthetic/🧬/{i}':row for i in range(906)}
result = classifier.classify_rows(paths)
if list(result) != list(paths) or any(not item['defer'] for item in result.values()): raise AssertionError('path omission')
for invalid in ({'good':row,'bad':{}},{'':row}):
    try: classifier.classify_rows(invalid)
    except ValueError as error:
        if 'bad' in invalid and 'bad' not in str(error): raise AssertionError('missing invalid path')
    else: raise AssertionError('invalid input accepted')
print(f"{len(fixture['cases'])} neutral cases and 906-path preservation passed; no authority or winner")
