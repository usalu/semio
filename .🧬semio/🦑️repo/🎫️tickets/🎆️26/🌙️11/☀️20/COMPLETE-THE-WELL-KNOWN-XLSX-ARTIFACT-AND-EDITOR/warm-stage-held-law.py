import json
import sys
from pathlib import Path
expected=json.loads((Path(__file__).parent/'🗑️generated/warm-held/expected.json').read_text())
actual=json.loads(sys.argv[1])
assert actual==expected,(actual,expected)
print('warm-stage fixture matches the independent JSON contract')
