#!/usr/bin/env python3
"""🧪️ Brings the laws the head script leaves out into the build copy, after the checkout rule they expect: the independent history-lines
law and the archive-admission law, each with the line that mounts it. history-lines-apply.py [<copy root>]; re-running is a no-op."""
import os, shutil, sys

ticket = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(ticket, *[os.pardir] * 7))
copy = os.path.abspath(sys.argv[1]) if sys.argv[1:] else os.path.join(root, '.cache/native-mcp/src')
tests = '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/'
law, host = tests + '🧪️history-lines/', tests + '🧪️supersede-replay/🦀️.rs'
line = 'include!("../🧪️history-lines/🦀️.rs");'
text = open(os.path.join(copy, host), encoding='utf-8').read()
os.makedirs(os.path.join(copy, law), exist_ok=True)
for name in sorted(os.listdir(os.path.join(root, law))):
    shutil.copyfile(os.path.join(root, law, name), os.path.join(copy, law, name))
if line not in text:
    lines = text.split('\n')
    at = max(index for index, row in enumerate(lines) if row.startswith('include!(')) + 1
    lines.insert(at, line)
    open(os.path.join(copy, host), 'w', encoding='utf-8').write('\n'.join(lines))
load = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/'
admission = load + '🧪️tests/🎟️original-archive-admission/🦀️.rs'
mount = '#[cfg(test)]\n#[path = "🧪️tests/🎟️original-archive-admission/🦀️.rs"]\nmod original_archive_admission_laws;\n'
os.makedirs(os.path.dirname(os.path.join(copy, admission)), exist_ok=True)
shutil.copyfile(os.path.join(root, admission), os.path.join(copy, admission))
source = open(os.path.join(copy, load + '🦀️.rs'), encoding='utf-8').read()
if 'mod original_archive_admission_laws;' not in source:
    open(os.path.join(copy, load + '🦀️.rs'), 'w', encoding='utf-8').write(source.rstrip('\n') + '\n\n' + mount)
print('history-lines and archive-admission laws in', copy)
