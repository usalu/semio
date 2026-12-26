#!/usr/bin/env python3
"""🔎️ Names child loans of exactly one item or byte that are not in the reviewed baseline: lint.py [--root <tree>] [--write-baseline].
Exit 1 when a function gained such a loan. The baseline counts loans per file and function."""
import collections, json, pathlib, re, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1] if '--root' in sys.argv else '/Users/ueli/Documents/semio')
here = pathlib.Path(__file__).parent
F = '🧰️framework/'
ROOTS = [F + '🛍️products/💻️os/🔨️modules/🏪️store', F + '🛍️products/💻️os/🔨️modules/🔌️plugin', F + '🔨️modules/🧵️job', F + '🔨️modules/🌱️value']
LOAN = re.compile(r'RetainedCloneGrant\s*\{\s*maximum_(?:items|copy_bytes)\s*:\s*1\s*,[^{}]*?\.\.\s*[A-Za-z_][\w.()]*\s*\}')
found = collections.Counter()
for base in ROOTS:
    for path in (root / base).rglob('*.rs'):
        name = str(path.relative_to(root))
        if re.search(r'🧪️|🧫️|tests?[./-]|/testing|test-support|laws', name):
            continue
        text = path.read_text(errors='replace')
        cut = re.search(r'^#\[cfg\(test\)\]\s*\nmod ', text, re.M)
        text = text[:cut.start()] if cut else text
        for match in LOAN.finditer(text):
            functions = re.findall(r'fn (\w+)', text[:match.start()])
            found[f'{name}::{functions[-1] if functions else "?"}'] += 1
baseline_path = here / '🔣️baseline.json'
if '--write-baseline' in sys.argv:
    baseline_path.write_text(json.dumps(dict(sorted(found.items())), ensure_ascii=False, indent=1) + '\n')
    sys.exit(print(sum(found.values()), 'loans in the baseline'))
baseline = json.loads(baseline_path.read_text())
new = {key: count - baseline.get(key, 0) for key, count in found.items() if count > baseline.get(key, 0)}
for key, count in sorted(new.items()):
    print(f'new one-item loan ({count}): {key}')
print(f'{sum(found.values())} one-item loans, {sum(new.values())} not in the baseline')
sys.exit(1 if new else 0)
