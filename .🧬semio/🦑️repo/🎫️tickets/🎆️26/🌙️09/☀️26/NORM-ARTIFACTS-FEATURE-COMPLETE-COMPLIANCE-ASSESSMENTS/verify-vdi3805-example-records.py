# 🔧️ Independently checks the authored Part 2 record vectors and unchanged other-sheet product records.
from pathlib import Path
import re, shlex, subprocess
root = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets')
expected = ['700','1'] + [''] * 40
expected[35], expected[41] = '3', '0'
changes = 0
files = 0
for path in sorted(root.glob('*/🗣️.dsl.semio')):
    original = subprocess.check_output(['git','show',':'+str(path)], text=True)
    actual = path.read_text()
    split = lambda text: re.split(r'(?m)(?=^  [A-Z][A-Z0-9-]* \{manufacturer-code=)', text)
    before, after = split(original), split(actual)
    assert len(before) == len(after), path
    file_changes = 0
    for old, new in zip(before, after):
        if old == new:
            continue
        header = old.split('\n',1)[0]
        assert re.search(r'\] 2 \[ \{family=',header), path
        pattern = r'(?<=\{family="700" fields=\[ )([^\]]+)(?= \] extensions=)'
        old_matches = list(re.finditer(pattern, old)); new_matches = list(re.finditer(pattern, new))
        assert len(old_matches) == len(new_matches) == 1, path
        old_m, new_m = old_matches[0], new_matches[0]
        assert shlex.split(old_m.group(1))[1] == 'de', path
        assert shlex.split(new_m.group(1)) == expected, path
        assert old[:old_m.start()] == new[:new_m.start()] and old[old_m.end():] == new[new_m.end():], path
        file_changes += 1
    if file_changes:
        files += 1
        changes += file_changes
assert (files, changes) == (8,9), (files, changes)
assert not list(root.rglob('*.pack.semio')) and not list(root.rglob('*.json'))
print(f'{files} DSL assets: {changes} Part 2 records; field 2=1, field 36=3, fields 40/41 empty, field 42=0; other content unchanged; no packed or JSON companions')
