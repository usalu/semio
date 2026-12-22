"""📅 Update explicit workbook constructors for the projected date epoch."""
import re
from pathlib import Path

root = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
mask = re.compile(r"""//[^\n]*|/\*[\s\S]*?\*/|r(#+)"[\s\S]*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'""")
for path in root.rglob('*.rs'):
    if path.name.startswith('🦀') and path.parent.name.endswith('snapshot'):
        continue
    text = path.read_text()
    masked = mask.sub(lambda m: ' ' * len(m.group()), text)
    insertions = []
    for match in re.finditer(r'\bXlsxWorkbook\s*\{', masked):
        start = match.end()
        prefix = masked[max(0, match.start()-30):match.start()]
        if re.search(r'(?:->|\bstruct|\bimpl)\s*$', prefix):
            continue
        depth = 1
        top_update = False
        for index in range(start, len(masked)):
            char = masked[index]
            if char in '{[(': depth += 1
            elif char in '}])': depth -= 1
            if depth == 1 and masked[index:index+2] == '..': top_update = True
            if depth == 0: break
        if not top_update:
            insertions.append(start)
    for index in reversed(insertions): text = text[:index] + ' date_1904: false,' + text[index:]
    if insertions:
        path.write_text(text)
        print(path, len(insertions))
