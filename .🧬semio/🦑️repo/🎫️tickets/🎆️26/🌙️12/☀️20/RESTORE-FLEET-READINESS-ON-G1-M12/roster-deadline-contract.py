"""🧪 Check the roster contract independently of the schema validator."""
from pathlib import Path
import json
fixture = json.loads(Path(__file__).with_name('roster-deadline-contract.cases.json').read_text())
for case in fixture['cases']:
    value = case.get('input')
    result = 'missing' if case.get('missing') else 'ok' if type(value) is int and value > 0 else 'invalid'
    assert result == case['expected'], case['name']
print(json.dumps({'cases': len(fixture['cases']), 'oracle': 'independent-python', 'rustExecuted': False}))
