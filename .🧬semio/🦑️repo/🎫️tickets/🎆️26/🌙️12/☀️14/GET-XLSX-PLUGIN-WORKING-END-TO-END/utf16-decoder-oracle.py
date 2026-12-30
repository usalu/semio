import json
from pathlib import Path
from lxml import etree

path=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧪️tests/🧫️fixtures/utf16.json')
fixture=json.loads(path.read_text())
for case in fixture['cases']:
    data=bytes.fromhex(case['hex']); codec='utf-16-le' if case['order']=='little' else 'utf-16-be'
    try: decoded=data.decode(codec, errors='strict')
    except UnicodeDecodeError:
        assert 'error' in case
    else:
        assert decoded == case['text']
        assert etree.fromstring(decoded.encode()).text == '雪😀'
print('Python strict UTF-16 and lxml XML fixture oracle: pass')
