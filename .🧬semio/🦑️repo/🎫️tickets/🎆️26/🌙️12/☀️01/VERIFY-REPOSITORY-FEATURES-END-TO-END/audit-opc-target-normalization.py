"""🔗 Pin the existing OPC target resolution semantics independently."""
from pathlib import Path
import json

def current(owner, target):
    if target.startswith('/'):
        return target[1:]
    base = owner[:owner.rfind('/') + 1] if '/' in owner else ''
    out = []
    for seg in (base + target).split('/'):
        if seg in ('', '.'):
            continue
        if seg == '..':
            if out:
                out.pop()
        else:
            out.append(seg)
    return '/'.join(out)

cases = [('', 'xl/workbook.xml', 'xl/workbook.xml'), ('xl/workbook.xml', 'worksheets/sheet1.xml', 'xl/worksheets/sheet1.xml'), ('xl/workbook.xml', '../other/./x', 'other/x'), ('xl/workbook.xml', '/xl/../x', 'xl/../x'), ('xl/workbook.xml', '//a', '/a'), ('', '../../a', 'a'), ('xl/workbook.xml', '', 'xl'), ('xl/ü.xml', './表/../甲.xml', 'xl/甲.xml'), ('x', '/', '')]
for owner, target, expected in cases:
    assert current(owner, target) == expected, (owner, target)
print(json.dumps(cases, ensure_ascii=False))
