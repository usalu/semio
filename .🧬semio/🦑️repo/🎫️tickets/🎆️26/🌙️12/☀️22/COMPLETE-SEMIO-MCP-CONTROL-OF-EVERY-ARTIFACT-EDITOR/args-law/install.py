#!/usr/bin/env python3
"""⚖️ Puts the declared-arguments law into the repository beside the argument schema, with the exemptions as its fixture:
python3 install.py [--root <tree>] [--check]. Install it together with the declarations, or it is red."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
TEST = '🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/🧪️tests/⚖️declared-arguments/'
FILES = {TEST + '🟦️.ts': os.path.join(HERE, 'repo/declared-arguments.ts'), TEST + '🧫️fixtures/🔣️.json': os.path.join(HERE, 'exemptions.json')}
stale = [path for path, source in FILES.items() if not os.path.exists(path) or open(path, encoding='utf-8').read() != open(source, encoding='utf-8').read()]
if '--check' in args:
    sys.exit('not installed: ' + ', '.join(stale) if stale else None)
for path in stale:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8').write(open(FILES[path], encoding='utf-8').read())
print(len(stale), 'files written')
