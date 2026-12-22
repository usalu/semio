"""🧮️ Compare neutral completion cases with openpyxl tokenization."""
import json
import re
from pathlib import Path
from openpyxl.formula.tokenizer import Tokenizer

root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/🧪️tests/completion-cases.json'
for case in json.loads(fixture.read_text()):
    value, caret = case['value'], case['caret']
    source = value
    if source[-1:].isalpha():
        source += '()'
    source += ')' * max(0, source.count('(') - source.count(')'))
    offset = 1
    result = None
    for token in Tokenizer(source).items:
        start, end = offset, offset + len(token.value)
        offset = end
        if token.type != 'FUNC' or token.subtype != 'OPEN':
            continue
        end = min(end - 1, len(value))
        if start < caret <= end:
            storage = re.match(r'(?:(?:_xlfn|_xlws)\.)+', value[start:caret], re.I)
            if storage: start += len(storage.group())
            prefix = value[start:caret].upper()
            candidates = [name for name in case['names'] if name.startswith(prefix)]
            if candidates:
                result = {'start': start, 'end': end, 'candidates': candidates}
    assert result == case['expected'], (case, result)
print('openpyxl completion token oracle: all cases pass')
