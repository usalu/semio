#!/usr/bin/env python3
"""🧾️ Writes changes.json from the difference of the perf clone to the frozen copy it was taken from (the small refusal type
of the receiving path; the host poll loop of that clone is a separate change and left out). python3 generate.py"""
import difflib, json, os, re, subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
N = '/Users/ueli/Documents/semio/.cache/native-mcp'
run = subprocess.run(['diff', '-rq', '-x', 'node_modules', '-x', 'target', '-x', '.cache', 'perf-src', 'src'], cwd=N, capture_output=True, text=True)
files = [m.group(1) for m in (re.match(r'Files perf-src/(.*) and src/(.*) differ', line) for line in run.stdout.splitlines()) if m]
changes = {}
for path in files:
    if '/🖥️host/🔁️poll/' in path:
        continue
    before = open(f'{N}/src/{path}', encoding='utf8').read().splitlines(keepends=True)
    after = open(f'{N}/perf-src/{path}', encoding='utf8').read().splitlines(keepends=True)
    whole = ''.join(before)
    hunks = []
    for group in difflib.SequenceMatcher(a=before, b=after, autojunk=False).get_grouped_opcodes(0):
        low, high, new_low, new_high = group[0][1], group[-1][2], group[0][3], group[-1][4]
        context = 1
        while True:
            start, end = max(0, low - context), min(len(before), high + context)
            old = ''.join(before[start:end])
            if whole.count(old) == 1:
                break
            context += 1
        new = ''.join(before[start:low]) + ''.join(after[new_low:new_high]) + ''.join(before[high:end])
        hunks.append([old, new])
    changes[path] = hunks
json.dump(changes, open(f'{HERE}/changes.json', 'w', encoding='utf8'), ensure_ascii=False, indent=1)
print(len(changes), 'files', sum(map(len, changes.values())), 'hunks')
