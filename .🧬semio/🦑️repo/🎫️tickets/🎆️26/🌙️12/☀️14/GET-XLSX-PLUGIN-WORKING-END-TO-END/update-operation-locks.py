import pathlib, re
root = pathlib.Path(__file__).parent
paths = (root / '🗑️generated/tracked-locks.txt').read_text().splitlines()
paths = [pathlib.Path(p) for p in paths if not p.startswith('.🧬semio/')]
paths.sort(key=lambda p: (0 if str(p).startswith('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/') else 1 if str(p) == '🌎️hub/Cargo.lock' else 2, str(p)))
pattern = re.compile(r'(?ms)(^name = "semio-plugin-tool-run-operations"\nversion = [^\n]+\ndependencies = \[\n)(.*?)(^\])')
updated, current, missing = [], [], []
for path in paths:
    text = path.read_text()
    match = pattern.search(text)
    if not match:
        continue
    if 'name = "semio-framework-value-native-decoding-loan"' not in text:
        missing.append(str(path)); continue
    rows = match.group(2).splitlines(keepends=True)
    row = ' "semio-framework-value-native-decoding-loan",\n'
    if row in rows:
        current.append(str(path)); continue
    rows.append(row)
    replacement = match.group(1) + ''.join(sorted(set(rows))) + match.group(3)
    path.write_text(text[:match.start()] + replacement + text[match.end():])
    updated.append(str(path))
report = '# Tool Run Operations Lock Rows\n\n' + f'Updated: {len(updated)}. Already current: {len(current)}. Missing loan package: {len(missing)}.\n\n' + '\n'.join('- `' + p + '`' for p in updated) + '\n'
(root / 'operation-locks.md').write_text(report)
print(f'updated={len(updated)} current={len(current)} missing={len(missing)}')
print('\n'.join(missing))
