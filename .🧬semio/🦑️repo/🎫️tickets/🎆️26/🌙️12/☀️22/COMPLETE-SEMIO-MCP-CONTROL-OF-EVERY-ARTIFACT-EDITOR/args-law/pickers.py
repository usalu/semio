#!/usr/bin/env python3
"""🗂️ Every command that opens a file dialog names the command that imports the file (`ActionArgDef::file_pick`), and that
command exists: python3 pickers.py [--root <tree>]. Static: command modules that build `RequestFileOpen`."""
import os, re, sys

args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
text = {}
for root, _, files in os.walk('✏️s/🔌️plugins'):
    if '🧪️' in root or '🧫️' in root:
        continue
    for name in files:
        if name.endswith('.rs'):
            path = os.path.join(root, name)
            text[path] = open(path, encoding='utf-8', errors='replace').read()


def artifact(path):
    return '/'.join(path.split('/')[2:5])


rows = []
for path, body in text.items():
    if 'RequestFileOpen' not in body or '🎮️commands' not in path:
        continue
    module = re.sub(r'^[^a-z]*', '', path.split('/')[-2]).replace('-', '_')
    owner = artifact(path)
    peers = [other for other in text if artifact(other) == owner]
    pickers = sorted({m.group(1) for other in peers for m in re.finditer(r'"(\w+)"\s+as\s+"[\w-]+"\s*=>\s*%s::' % module, text[other])})
    for picker in pickers:
        declared = next((m for other in peers for m in [re.search(r'"%s"\s*,\s*[\w:]*ActionArgDef::file_pick\(\s*"(\w+)"' % picker, text[other])] if m), None)
        if not declared:
            rows.append(f'{owner} {picker}: names no import command')
        elif not any('"%s"' % declared.group(1) in text[other] for other in peers):
            rows.append(f'{owner} {picker}: imports through `{declared.group(1)}`, which the app does not declare')
print('\n'.join(sorted(rows)))
print(len(rows), 'file-picking commands without a working import link')
sys.exit(1 if rows else 0)
