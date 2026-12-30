import json, re
from pathlib import Path
cases = json.loads(Path(__file__).with_name('core-cache-no-store.cases.json').read_text())
items = re.compile(r'(?:[^,"\\]|\\.|"(?:[^"\\]|\\.)*")+')
for row in cases:
    found = any(part.split('=', 1)[0].strip().lower() == 'no-store' for part in items.findall(row['header'] or ''))
    assert found == row['blocked'], row
print(len(cases), 'independent directive tokenizer vectors passed')
