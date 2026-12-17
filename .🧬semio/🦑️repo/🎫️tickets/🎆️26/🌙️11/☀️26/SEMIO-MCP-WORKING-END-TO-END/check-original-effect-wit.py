import json
import re
import sys
from pathlib import Path

cases = json.loads(Path(__file__).with_name('original-effect-wit-cases.json').read_text())
source = Path(sys.argv[1]).read_text()
variants = re.search(r'variant effect \{([^}]+)\}', source).group(1)
for name, fields in cases.items():
    record = f'{name}-effect'
    assert f'{name}({record}),' in variants, name
    body = re.search(rf'record {record} \{{([^}}]+)\}}', source).group(1)
    assert list(re.findall(r'([\w-]+):\s*([^\s,]+)', body)) == list(fields.items()), name
print(f'{len(cases)} original effect declarations verified')
