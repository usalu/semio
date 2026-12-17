from pathlib import Path
import hashlib
import os
import re

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END")
path = Path("✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️overview.ts")
snapshot = Path('/Users/ueli/.lv/o/3f08/s/source-bf30dda1')
base = (snapshot / path).read_text().splitlines(keepends=True)
patch = (ticket / '🧰️scripts/en1998-tank-uls-bunding-source-delta.patch').read_text().splitlines(keepends=True)
start = patch.index(f'--- a/{path}\n') + 2
end = next((i for i in range(start, len(patch)) if patch[i].startswith('--- ')), len(patch))
assert patch[start - 1] == f'+++ b/{path}\n'
result = []
line = 0
for change in patch[start:end]:
    if change.startswith('@@ '):
        hunk = re.match(r'^@@ -(\d+)(?:,\d+)? \+', change)
        assert hunk
        start_line = int(hunk[1]) - 1
        assert line <= start_line
        result.extend(base[line:start_line])
        line = start_line
    elif change[0] == '+':
        result.append(change[1:])
    else:
        assert change[0] in (' ', '-') and base[line] == change[1:]
        if change[0] == ' ':
            result.append(base[line])
        line += 1
result.extend(base[line:])
restored = ''.join(result)
assert all(marker in restored for marker in ('exerciseTankBunding', 'exerciseTankPipingUls', 'the EN 1998 catalogue links each'))
ve45 = '    ["VE-45-MAINTENANCE-SCOPE", "din16798-17.maintenance-scope."],'
assert restored.count(ve45) == 1 and 'VE-46-TERMINAL-SELECTION' not in restored
restored = restored.replace(ve45, ve45 + '\n    ["VE-46-TERMINAL-SELECTION", "din16798-17.terminal-selection."],')
bund = '  await shell.getByText(language("Source: Containment calculation C-1", "Quelle: Containment calculation C-1")).first().waitFor({ timeout: policy.actionWaitMs });'
assert restored.count(bund) == 1
restored = restored.replace(bund, bund + '\n  for (const id of ["computed", "limit", "utilization"]) {\n    expect(await shell.locator(rowSelector(`norm-inspection.check.${id}`)).count()).toBe(0);\n  }')
old = path.read_bytes()
assert hashlib.sha256(old).hexdigest().startswith('c7b94d90ab1628908b04'), 'Live file is no longer the known reverted revision'
tmp = ticket / '🗑️generated' / 'recovered-norms-overview.tmp'
assert not tmp.exists()
tmp.write_text(restored)
if path.read_bytes() != old:
    tmp.unlink()
    raise RuntimeError('Live source changed during recovery')
os.replace(tmp, path)
print('Restored', hashlib.sha256(old).hexdigest(), 'to', hashlib.sha256(path.read_bytes()).hexdigest())
