from pathlib import Path
import json,tomllib
fixture=json.loads(Path(__file__).with_suffix('.json').read_text())
manifest=tomllib.loads(Path(fixture['manifest']).read_text())
assert manifest['package']['name']==fixture['crate']
assert manifest['dependencies'][fixture['dependency']]['workspace'] is True
print('Lowpoly command dependency contract passed')
