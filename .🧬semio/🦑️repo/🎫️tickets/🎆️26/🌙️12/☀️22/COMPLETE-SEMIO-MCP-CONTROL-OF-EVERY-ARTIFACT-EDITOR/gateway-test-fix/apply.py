#!/usr/bin/env python3
"""🧷️ The gateway quick tests read their framework-actions fixture from the folder it lies in: python3 apply.py [--root <tree>]
[--check] (default: the live tree; safe to run twice)."""
import os, sys

args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
PATH = '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔬️quick/🦀️.rs'
OLD = 'include_str!("🧫️fixtures/framework-actions.json")'
NEW = 'include_str!("../🧫️fixtures/framework-actions.json")'
text = open(PATH, encoding='utf-8').read()
if not os.path.exists(os.path.join(os.path.dirname(os.path.dirname(PATH)), '🧫️fixtures/framework-actions.json')):
    sys.exit('the fixture is missing')
if NEW in text:
    print('applied')
    sys.exit()
if '--check' in args:
    sys.exit('not applied: ' + PATH)
if text.count(OLD) != 1:
    sys.exit(f'{PATH}: {text.count(OLD)} matches')
open(PATH, 'w', encoding='utf-8').write(text.replace(OLD, NEW))
print('wrote', PATH)
