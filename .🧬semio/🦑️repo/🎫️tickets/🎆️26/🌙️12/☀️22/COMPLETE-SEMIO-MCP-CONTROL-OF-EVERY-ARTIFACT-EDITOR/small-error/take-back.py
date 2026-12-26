#!/usr/bin/env python3
"""↩️ Takes the small refusal type out of a tree again: take-back.py --root <tree> [--check]. All or nothing."""
import json, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
planned = {}
for path, hunks in json.loads((pathlib.Path(__file__).parent / 'changes.json').read_text()).items():
    text = (root / path).read_text()
    for old, new in reversed(hunks):
        if text.count(new) != 1:
            sys.exit(f'applied text {text.count(new)}x in {path}: {new[:100]!r}')
        text = text.replace(new, old)
    planned[path] = text
if '--check' not in sys.argv:
    for path, text in planned.items():
        (root / path).write_text(text)
print(('would take back ' if '--check' in sys.argv else 'took back ') + f'{len(planned)} files')
