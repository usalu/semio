"""🛂️ Checks the browser admission command using SQLite's JSON reader."""
import json
import sqlite3
from pathlib import Path

case = json.loads(Path(__file__).with_name('bim-speed-admission.json').read_text())
db = sqlite3.connect(':memory:')
args = [row[0] for row in db.execute('select value from json_each(?) order by key', (json.dumps(case['command']),))]
assert args[:5] == ['capacity', 'run', '--memory=3072', '--cpu=1', '--']
assert args[5:11] == ['repo', 'tools', 'exec', '--light', 'bun', '--']
assert args[11:] == [case['script'], '--url', case['origin'], '--model', case['model'], '--out', case['output']]
print('SQLite confirms governed speed browser command')
