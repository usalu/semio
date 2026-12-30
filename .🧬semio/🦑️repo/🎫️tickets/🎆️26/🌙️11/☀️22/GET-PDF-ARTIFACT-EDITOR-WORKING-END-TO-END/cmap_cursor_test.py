"""🧪 Cursor admission, cancellation, precedence and source custody."""
import json
from pathlib import Path
from cmap_cursor import Cursor

cases = json.loads(Path(__file__).with_name('cmap-cursor-cases.json').read_text())['cases']
for case in cases:
    source = case['mappings']
    cursor = Cursor(bytes.fromhex(case['code']), source)
    cursor.step(admitted=False)
    assert cursor.index == 0 and not cursor.done
    cursor.step(cancelled=True)
    assert cursor.index == 0 and not cursor.done
    while not cursor.done:
        before = cursor.index
        cursor.step()
        assert 0 <= cursor.index - before <= 1
    assert cursor.text() == case['expected'], case['name']
    assert source is cursor.mappings
print(f'{len(cases)} cursor cases passed')
