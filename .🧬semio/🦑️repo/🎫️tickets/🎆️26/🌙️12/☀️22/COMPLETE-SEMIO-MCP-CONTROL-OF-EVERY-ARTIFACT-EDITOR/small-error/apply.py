#!/usr/bin/env python3
"""🧾️ The receiving path's refusal keeps its causes behind one pointer (40 bytes instead of about 2.6 KB moved by value).
python3 apply.py --root <tree> [--check] (safe to run twice; changes.json is written by generate.py)."""
import json, os, sys

args = sys.argv[1:]
check = '--check' in args
rest = [a for a in args if a != '--check']
if len(rest) != 2 or rest[0] != '--root' or not os.path.isdir(rest[1]):
    sys.exit('usage: apply.py --root <tree> [--check]')
root = rest[1]
changes = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'changes.json'), encoding='utf8'))
planned, applied, pending = {}, 0, 0
for path, hunks in changes.items():
    text = open(os.path.join(root, path), encoding='utf8').read()
    for old, new in hunks:
        if new in text:
            applied += 1
        elif text.count(old) == 1:
            text = text.replace(old, new)
            pending += 1
        else:
            sys.exit(f'anchor {text.count(old)}x in {path}: {old[:120]!r}')
    planned[path] = text
if check:
    print(f'anchors hold: {applied} applied, {pending} to apply')
    sys.exit(0)
for path, text in planned.items():
    if open(os.path.join(root, path), encoding='utf8').read() != text:
        open(os.path.join(root, path), 'w', encoding='utf8').write(text)
print(f'applied: {pending} hunks, {applied} already there')
