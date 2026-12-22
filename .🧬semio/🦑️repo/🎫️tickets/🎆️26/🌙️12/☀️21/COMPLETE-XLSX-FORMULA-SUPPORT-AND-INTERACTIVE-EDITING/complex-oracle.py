"""🧲 Run the common complex fixture cases through LibreOffice."""
import json
from pathlib import Path
import runpy
import sys

base = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
fixture = json.loads((base / '🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧲️complex.json').read_text())['cases'][0]
selected = list(range(1, 12)) + [19, 20, 22]
cases = [{'formula': fixture['sheets'][0]['cells'][f'A{index}'][1:], 'result': fixture['expected'][f'S!A{index}']} for index in selected]
ticket = Path(__file__).parent
output = ticket / '🗑️generated' / 'complex-oracle'
output.mkdir(parents=True, exist_ok=True)
source = output / 'complex-common.json'
source.write_text(json.dumps(cases))
sys.argv = [str(ticket / 'libreoffice-oracle.py'), str(source.resolve()), str(output.resolve())]
runpy.run_path(sys.argv[0], run_name='__main__')
