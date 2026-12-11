from pathlib import Path
import re

root = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts')
paths = list(root.glob('*/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📚️catalogue/🧪️tests/**/*.rs'))
changed = 0
for path in paths:
    text = path.read_text()
    matches = list(re.finditer(r'(?<![:\w])render(?:_with_cases)?\(', text))
    for match in reversed(matches):
        depth = 1
        pos = match.end()
        while depth and pos < len(text):
            if text[pos] == '(':
                depth += 1
            elif text[pos] == ')':
                depth -= 1
            pos += 1
        body = text[match.end():pos - 1]
        suffix = ' None' if body.rstrip().endswith(',') else ', None'
        text = text[:pos - 1] + suffix + text[pos - 1:]
        changed += 1
    if matches:
        path.write_text(text)
print('test calls', changed)
