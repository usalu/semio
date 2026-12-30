import json, os, pathlib, subprocess
root = pathlib.Path.cwd()
base = root / '🧰️framework/🛍️products/💻️os/🔨️modules'
archive = base / '📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs'
store = base / '🏪️store/🧩️composition/🚪️open/🦀️.rs'
identity = store.parent / '📏️identity-bytes.json'
member = archive.parent / '📏️member-bytes.json'
decoder = base / '📡️spr/🧵️channel/🧩️command-decode/📦️archive-decode/🦀️.rs'
original = base / '📡️spr/🧵️channel/🧩️command-decode/🎟️original/🦀️.rs'
fixture = json.loads((original.parent / '🧪️tests/📏️archive-fields.json').read_text())
def extract(path, start, end):
    text = path.read_text()
    return start + text.split(start, 1)[1].split(end, 1)[0] + end
schema = ''
for name, source in [('DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES', member), ('DOCUMENT_ARCHIVE_MEMBER_IDENTITY_MAXIMUM_BYTES', identity)]:
    text = extract(archive, 'pub const ' + name + ': usize = {', '};')
    begin = text.index('include_bytes!(')
    finish = text.index(')', begin) + 1
    text = text[:begin] + 'include_bytes!(r#"' + str(source) + '"#)' + text[finish:]
    schema += text + '\n'
store_const = extract(store, 'pub const MEMBER_OPEN_IDENTITY_BYTES: usize = {', '};').replace('include_bytes!("📏️identity-bytes.json")', 'include_bytes!(r#"' + str(identity) + '"#)')
helper = extract(decoder, 'pub(super) const fn document_archive_member_field_maximum(identity: bool) -> usize {', '\n}')
helper = helper.replace('pub(super) ', '')
assert '4..=13=>self.field((stage-4)as usize,true,document_archive_member_field_maximum(true),reader,cx)?' in original.read_text()
assert 'archive_field_limit(self.archive_payload,document_archive_member_field_maximum(false))' in original.read_text()
assert 'reader.read_bounded_bytes(document_archive_member_field_maximum(true))?' in decoder.read_text()
assert 'reader.read_bounded_bytes(document_archive_member_field_maximum(false))?' in decoder.read_text()
checks = ['assert_eq!(MEMBER_OPEN_IDENTITY_BYTES, archive_schema::DOCUMENT_ARCHIVE_MEMBER_IDENTITY_MAXIMUM_BYTES);']
for identity_flag, section in [('true', 'identity'), ('false', 'member')]:
    group = fixture[section]
    checks.append('assert_eq!(document_archive_member_field_maximum(' + identity_flag + '), ' + str(group['maximum']) + ');')
    for row in group['cases']:
        checks.append('assert_eq!(' + str(row['length']) + ' <= document_archive_member_field_maximum(' + identity_flag + '), ' + str(row['admitted']).lower() + ');')
source = 'mod archive_schema {\n' + schema + '}\n' + store_const + '\n' + helper + '\nfn main(){\n' + '\n'.join(checks) + '\n}\n'
out = pathlib.Path(__file__).parent / '🗑️generated' / 'archive-field-hunk'
out.mkdir(parents=True, exist_ok=True)
rustc = '/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([rustc, '--edition=2021', '-', '-o', str(out / 'check')], input=source, text=True, check=True, timeout=12)
subprocess.run([str(out / 'check')], check=True, timeout=5)
print('actual source constants and selector compiled and matched every neutral boundary; decoder callsites checked textually')
