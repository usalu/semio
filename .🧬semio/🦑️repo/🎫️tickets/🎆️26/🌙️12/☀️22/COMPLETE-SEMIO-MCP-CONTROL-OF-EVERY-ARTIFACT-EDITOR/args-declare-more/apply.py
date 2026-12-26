#!/usr/bin/env python3
"""🤝️ The declarations args-declare and camera-args do not write (they read the generated descriptors): each row of
changes.json names a file, and each `action_args` call it adds is placed by its verb, so surrounding lines may change.
An existing declaration of fewer arguments is completed, one that holds other arguments is reported and kept.
python3 apply.py --root <tree> [--check] (safe to run twice; exit 1 when a verb has no place or a conflict)."""
import json, os, re, sys

args = sys.argv[1:]
check = '--check' in args
rest = [a for a in args if a != '--check']
if len(rest) != 2 or rest[0] != '--root' or not os.path.isdir(rest[1]):
    sys.exit('usage: apply.py --root <tree> [--check]')
root = rest[1]
changes = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'changes.json'), encoding='utf8'))
CALL = re.compile(r'\.action_args\("(\w+)", vec!\[(.*)\]\)\s*$')


def names(body):
    return {key.split('.')[0] for key in re.findall(r'ActionArgDef::shared\(\s*"([\w.]+)"', body)} | set(re.findall(r'ActionArgDef::(?!shared)\w+\(\s*"(\w+)"', body))


planned, placed, held, open_rows = {}, 0, 0, []
for path, hunks in changes.items():
    lines = open(os.path.join(root, path), encoding='utf8').read().split('\n')
    wanted = {}
    for old, new in hunks:
        for line in new.split('\n'):
            call = CALL.search(line)
            if call and line not in old.split('\n'):
                wanted[call.group(1)] = call.group(0).rstrip()
    for verb, call in wanted.items():
        declared = [n for n, line in enumerate(lines) if f'.action_args("{verb}",' in line]
        if declared:
            have = set().union(*(names(lines[n]) for n in declared))
            need = names(call)
            if need <= have:
                held += 1
            elif len(declared) == 1 and have <= need and CALL.search(lines[declared[0]]):
                lines[declared[0]] = lines[declared[0]][:lines[declared[0]].index('.action_args(')] + call
                placed += 1
            else:
                open_rows.append(f'{path}: {verb} declares {sorted(have)}, wanted {sorted(need)}')
            continue
        before = [n for n, line in enumerate(lines) if f'.action_interactive_job("{verb}",' in line]
        after = [n for n, line in enumerate(lines) if f'.command_args("{verb}",' in line]
        if len(before) == 1:
            lines.insert(before[0], lines[before[0]][:len(lines[before[0]]) - len(lines[before[0]].lstrip())] + call)
            placed += 1
        elif len(after) == 1:
            lines.insert(after[0] + 1, lines[after[0]][:len(lines[after[0]]) - len(lines[after[0]].lstrip())] + call)
            placed += 1
        else:
            open_rows.append(f'{path}: {verb} has no place ({len(before)} job lines, {len(after)} command lines)')
    planned[path] = '\n'.join(lines)
if not check:
    for path, text in planned.items():
        if open(os.path.join(root, path), encoding='utf8').read() != text:
            open(os.path.join(root, path), 'w', encoding='utf8').write(text)
print(f'{"to place" if check else "placed"}: {placed}, declared already: {held}, open: {len(open_rows)}')
for row in open_rows:
    print(row)
sys.exit(1 if open_rows else 0)
