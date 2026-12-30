import json, unicodedata
from pathlib import Path
p = Path(__file__).parent / '🗑️generated/lt/tree/🧰️framework/🔨️modules/🖼️canvas/🧪️tests/🧫️fixtures/🔡️code-text/🔣️.json'
for row in json.loads(p.read_text())['hits']:
    left = 0
    byte = 0
    for char in row['text']:
        width = 0 if unicodedata.combining(char) else 2 if unicodedata.east_asian_width(char) in ('W', 'F') else 1
        if row['cell'] < left + width / 2: break
        left += width
        byte += len(char.encode())
    assert byte == row['byte'], row
print('six code hit cases passed')
