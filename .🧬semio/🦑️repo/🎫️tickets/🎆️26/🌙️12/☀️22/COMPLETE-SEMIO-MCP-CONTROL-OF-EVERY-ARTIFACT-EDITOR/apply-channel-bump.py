#!/usr/bin/env python3
"""🔖️Applies the staged channel version bump to the live tree and the build copy in one step: apply-channel-bump.py [--check]. Stage first with stage-channel-bump.ts (into 🗑️generated/bump/live); run only between builds."""
import difflib, os, sys
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(f'{T}/../../../../../../..'); COPY = f'{ROOT}/.cache/native-mcp/src'; STAGE = f'{T}/🗑️generated/bump/live'
check = sys.argv[1:] == ['--check']
read = lambda p: open(p, encoding='utf8').read()
planned = []
for stage, root in ((f'{T}/🗑️generated/bump/live', ROOT), (f'{T}/🗑️generated/bump/copy', COPY)):
    for folder, _, files in os.walk(stage):
        for name in files:
            path = os.path.relpath(os.path.join(folder, name), stage)
            old, new = read(f'{root}/{path}'), read(f'{stage}/{path}')
            a, b = old.splitlines(True), new.splitlines(True)
            assert len(a) == len(b) and all(o == n or any(o.replace(str(v), '27') == n for v in (25, 26)) for o, n in zip(a, b)), f'{root}/{path}: changed since it was staged (restage)'
            planned.append((f'{root}/{path}', new))
if not check:
    for path, text in planned: open(path, 'w', encoding='utf8').write(text)
print('would write' if check else 'wrote', len(planned), 'files')
