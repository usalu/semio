import copy, importlib.util, json, pathlib, subprocess, sys, tempfile

sys.dont_write_bytecode = True
here = pathlib.Path(__file__).parent
spec = importlib.util.spec_from_file_location('draft', here / 'fold-query-draft.py')
draft = importlib.util.module_from_spec(spec)
spec.loader.exec_module(draft)
cases = json.loads((here / 'fold-query-cases.json').read_text())['cases']
results = []
for case in cases:
    events = []
    before = copy.deepcopy(case)
    result = draft.observe(case['request'], case['view'], events)
    results.append(result)
    assert result['decision'] == case['decision'], case['name']
    assert result['reason'] == case['reason'], case['name']
    assert len(events) == case['events'] == 0, case['name']
    assert result['mayPublish'] is False, case['name']
    assert result['scope'] == 'local-fold', case['name']
    assert case == before, case['name']
    if result['decision'] == 'refused':
        assert result['rows'] == [], case['name']
    if case['name'] == 'missing is scoped':
        assert result['rows'][0]['status'] == 'missing-in-local-fold'
    if case['name'] == 'known put':
        altered = copy.deepcopy(result)
        result['rows'][0]['entry']['sha256'] = '0' * 64
        result['cursors']['g1-m01']['bytes'] = 999
        assert case == before, 'reply aliases view'
        results[-1] = altered
large = copy.deepcopy(cases[0])
large['request']['paths'] = [f'src/{i}' for i in range(43)]
assert draft.observe(large['request'], large['view'], [])['reason'] == 'request'
malformed = copy.deepcopy(cases[0])
malformed['view']['readFaults'] = False
assert draft.observe(malformed['request'], malformed['view'], [])['reason'] == 'unproven'
with tempfile.TemporaryDirectory(dir=here / '🗑️generated') as temporary:
    output = pathlib.Path(temporary) / 'results.json'
    output.write_text(json.dumps(results))
    subprocess.run(['repo', 'tools', 'exec', '--light', 'node', '--', str(here / 'fold-query-ajv.cjs'), str(here / 'fold-query-schema.json'), str(here / 'fold-query-cases.json'), str(output)], capture_output=True, text=True, check=True)
print(f'{len(cases)} draft cases passed; zero simulated journal events')
