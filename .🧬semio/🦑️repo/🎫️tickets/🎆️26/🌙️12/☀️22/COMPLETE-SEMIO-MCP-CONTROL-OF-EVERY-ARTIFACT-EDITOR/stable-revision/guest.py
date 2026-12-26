#!/usr/bin/env python3
"""🏷️ A revision survives close and reopen (guest side): the `revision` part counts persisted history facts of the whole
document (the store's history_facts, equal for a full load and a window) and digests the content of the document and its
composed members, instead of the session's command-log generation.
guest.py [--check] [--root <tree>]; needs window-history-refusal and the store's history_facts; usable more than once."""
import pathlib, sys
check = '--check' in sys.argv
root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1] if '--root' in sys.argv else '/Users/ueli/Documents/semio/.cache/native-mcp/store-b')
OS = root / '🧰️framework/🛍️products/💻️os/🔨️modules'
INSTANCE = OS / '🔌️plugin/🧵️instance'
texts = {}
def read(path):
    if path not in texts:
        texts[path] = path.read_text(encoding='utf8')
    return texts[path]
def sub(path, old, new):
    text = read(path)
    if new in text: return
    assert text.count(old) == 1, (path.name, old[:90], text.count(old))
    texts[path] = text.replace(old, new)

assert any('fn history_facts' in path.read_text(encoding='utf8') for path in (OS / '🏪️store/⚙️engine').rglob('*.rs')), 'the store has no history_facts yet'
APP = INSTANCE / '🔌️plugin-app-impl/🦀️.rs'
sub(APP, '''                let (head, cursor, can_undo, can_redo) = self.render_ctx().history_revision().await?;''', '''                let (head, _, can_undo, can_redo) = self.render_ctx().history_revision().await?;
                let (cursor, content) = (self.stores.store.history_facts(), self.render_ctx().history_content());''')
text = read(APP)
at = text.index('let (cursor, content) = ')
format_at = text.index('\\"cursor\\":{cursor}', at)
if '\\"content\\":\\"{content}\\"' not in text[format_at:format_at + 120]:
    texts[APP] = text[:format_at] + '\\"cursor\\":{cursor},\\"content\\":\\"{content}\\"' + text[format_at + len('\\"cursor\\":{cursor}'):]
VIEW = INSTANCE / '🖼️render/📥️staging/📜️history-view/🦀️.rs'
sub(VIEW, '''    /// 🧾️ Converts the authoritative command log into a typed host projection patch.''', '''    /// 🧬️ The digest of what the document and its composed members hold now, for a revision stamp; read after
    /// [`Self::history_revision`], whose cache refresh stamps the members.
    pub fn history_content(&self) -> String {
        let document = self.stores.store.content_revision_now();
        let members = self.history.history_view.as_ref().map_or(&[][..], |cache| cache.stamp.members.as_slice());
        history_content_digest(std::iter::once(("", document)).chain(members.iter().map(|(member, stamp)| (member.as_str(), stamp.revision))))
    }

    /// 🧾️ Converts the authoritative command log into a typed host projection patch.''')
if 'fn history_content_digest' not in read(VIEW):
    texts[VIEW] = read(VIEW).rstrip('\n') + '''

/// 🧬️ FNV-1a 64 over each owner's name, a zero byte and its content revision, as 16 hex digits.
pub(crate) fn history_content_digest<'a>(owners: impl Iterator<Item = (&'a str, [u8; 32])>) -> String {
    let digest = owners.fold(0xcbf2_9ce4_8422_2325_u64, |digest, (name, revision)| name.bytes().chain([0]).chain(revision).fold(digest, |digest, byte| (digest ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)));
    format!("{digest:016x}")
}

#[cfg(test)]
#[path = "🧪️tests/🧬️content-digest/🦀️.rs"]
mod content_digest_laws;
'''
sub(VIEW, '''            edit_count: u32::try_from(self.stores.store.envelope().vcs.edits.len()).unwrap_or(u32::MAX),''', '''            edit_count: u32::try_from(self.stores.store.envelope().vcs.edits.len() as u64 + self.stores.store.history_omitted().0).unwrap_or(u32::MAX),''')
def fnv(owners):
    digest = 0xcbf29ce484222325
    for name, fill in owners:
        for byte in name.encode() + b'\0' + bytes([fill]) * 32:
            digest = ((digest ^ byte) * 0x100000001b3) % (1 << 64)
    return f'{digest:016x}'
import json
CASES = [{"name": name, "owners": owners, "digest": fnv(owners)} for name, owners in [("a document", [["", 1]]), ("its content changed", [["", 2]]), ("with a member", [["", 1], ["slot/a", 3]]), ("the member changed", [["", 1], ["slot/a", 4]])]]
assert len({case["digest"] for case in CASES}) == len(CASES)
LAW = VIEW.parent / '🧪️tests/🧬️content-digest'
for path, text in {LAW / '🔣️.json': '[\n' + ',\n'.join('  ' + json.dumps(case) for case in CASES) + '\n]\n', LAW / '🦀️.rs': '''/// 🧬️ LAW: the content digest is the one the shared cases hold (computed by a second implementation), and differs whenever
/// the document or a member holds something else.
#[test]
fn content_digest_answers_the_shared_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("cases");
    for case in cases.as_array().expect("cases") {
        let owners = case["owners"].as_array().expect("owners").iter().map(|owner| (owner[0].as_str().expect("name"), [owner[1].as_u64().expect("fill") as u8; 32]));
        assert_eq!(super::history_content_digest(owners), case["digest"].as_str().expect("digest"), "{}", case["name"]);
    }
}
'''}.items():
    texts[path] = text
for path, text in texts.items():
    if not path.exists() or text != path.read_text(encoding='utf8'):
        print('would write' if check else 'wrote', path.relative_to(root))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding='utf8')
