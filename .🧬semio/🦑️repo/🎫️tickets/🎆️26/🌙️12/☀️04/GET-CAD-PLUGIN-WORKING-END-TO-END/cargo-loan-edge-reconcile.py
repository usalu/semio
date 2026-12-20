from pathlib import Path
import hashlib
import re
import subprocess

root = Path.cwd()
manifest = root / '🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/Cargo.toml'
report = Path(__file__).with_name('cargo-loan-edge-reconcile.md')
active = '✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock'
owner = 'semio-framework-replication-retained'
loan = 'semio-framework-value-native-decoding-loan'
pattern = re.compile(r'(?ms)^\[\[package\]\]\nname = "' + re.escape(owner) + r'"\n.*?(?=^\[\[package\]\]|\Z)')
command = ['rg', '-l', '-F', 'name = "' + owner + '"', '-g', 'Cargo.lock', '-uuu', '--glob', '!**/.cache/**', '--glob', '!.🧬semio/**']
paths = sorted(subprocess.run(command, cwd=root, check=True, capture_output=True, text=True).stdout.splitlines())
updated, skipped = [], []
for path in paths:
    if path == active:
        continue
    declaration = manifest.read_text().split('[dependencies]', 1)[1].split('[', 1)[0]
    if not re.search(r'^' + re.escape(loan) + r'\s*=', declaration, re.M):
        skipped.append(path + ' (direct dependency changed)')
        break
    file = root / path
    original = file.read_bytes().decode('utf-8')
    match = pattern.search(original)
    if match is None or original.count('name = "' + owner + '"') != 1 or original.count('name = "' + loan + '"') != 1:
        skipped.append(path + ' (missing or ambiguous package)')
        continue
    block = match.group()
    if ' "' + loan + '",' in block:
        continue
    anchor = ' "semio-framework-value-native-owned",\n'
    if block.count(anchor) != 1:
        skipped.append(path + ' (missing insertion anchor)')
        continue
    insertion = ' "' + loan + '",\n'
    new_block = block.replace(anchor, insertion + anchor, 1)
    updated_text = original[:match.start()] + new_block + original[match.end():]
    if new_block.replace(insertion, '', 1) != block or file.read_bytes().decode('utf-8') != original:
        skipped.append(path + ' (concurrent change)')
        continue
    file.write_bytes(updated_text.encode('utf-8'))
    if file.read_bytes().decode('utf-8') != updated_text:
        skipped.append(path + ' (post-write changed)')
        continue
    updated.append((path, hashlib.sha256(original.encode('utf-8')).hexdigest()))

report.write_text('# Cargo Loan Edge Reconciliation\n\n'
    + 'Added the direct retained-to-decoding-loan edge only where both unique package stanzas already existed. '
    + 'Each update was checked to reverse to the exact previous bytes by removing the inserted line. '
    + 'The active CAD artifact lock was excluded. Other dependency drift was not assessed.\n\n'
    + 'Updated files (' + str(len(updated)) + '):\n\n'
    + ''.join('- `' + path + '` — prior SHA-256 `' + digest + '`\n' for path, digest in updated)
    + '\nSkipped files (' + str(len(skipped)) + '):\n\n'
    + ''.join('- `' + path + '`\n' for path in skipped))
print('updated', len(updated), 'skipped', len(skipped), 'report', report)
