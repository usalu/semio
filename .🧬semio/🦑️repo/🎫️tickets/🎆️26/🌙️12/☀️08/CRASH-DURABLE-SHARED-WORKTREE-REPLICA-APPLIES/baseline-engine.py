"""🧪️ Builds the Rust engine crate as it was before this ticket, as a standalone crate in the ignored folder given as the current directory (a copy of `⚙️engine`): reverts the ticket's edits, pins the workspace values and makes every path dependency absolute. Usage: python baseline-engine.py <replica-directory> (run inside the copy)."""
import os, re, sys
R = sys.argv[1]
BACK = chr(92)
def edit(p, pairs):
    s = open(p, encoding='utf8').read()
    for new, old in pairs:
        assert s.count(new) == 1, (p, new[:60], s.count(new))
        s = s.replace(new, old)
    open(p, 'w', encoding='utf8').write(s)
edit('🦀️.rs', [
('#[path = "💽️persist/🦀️.rs"]\npub mod persist;\n#[path = "../⚓️durable/🦀️.rs"]\npub mod durable;', '#[path = "💽️persist/🦀️.rs"]\npub mod persist;'),
(', pub restored: u64, pub retry', ', pub retry'),
('    pub durability: durable::Durability,\n    pub torn: durable::TornLedger,\n}', '}'),
('durability: durable::Durability::new(settings.worktree.join(".cache").join("f")), torn: durable::TornLedger::default(), settings };', 'settings };'),
])
s = open('🦀️.rs', encoding='utf8').read()
i = s.index('                if hashed.sha256 != *known_sha && durable::verdict'); j = s.index('                    continue;\n                }\n', i) + len('                    continue;\n                }\n')
s = s[:i] + s[j:]
assert 'durable' not in s
open('🦀️.rs', 'w', encoding='utf8').write(s)
edit('💽️persist/🦀️.rs', [('        self.durability.settle()?;\n', '')])
s = open('🛬️follow/🦀️.rs', encoding='utf8').read()
s = re.sub(r'\n *(#\[cfg\(unix\)\]\n *)?if let Some\(parent\) = target\.parent\(\) \{ replica\.durability\.note\(parent\); \}', '', s)
s = s.replace('    { use std::io::Write; let mut file = fs::File::create(&staged)?; file.write_all(merged)?; file.sync_all()?; }', '    fs::write(&staged, merged)?;')
s = s.replace('CopyOptions { sync: Sync::Yes, ..CopyOptions::plain(&|| false) })?)', 'CopyOptions::plain(&|| false))?)')
i = s.index('/// 🩹️ Re-applies'); j = s.index('impl Replica {\n    /// 🛬️ Reads')
s = s[:i] + s[j:]
s = s.replace('blob::{blob_path, copy_verified, CopyOptions, Sync}, event::{Entry, Operation}}', 'blob::{blob_path, copy_verified, CopyOptions}, event::Operation}')
assert 'durab' not in s and 'Sync::Yes' not in s
open('🛬️follow/🦀️.rs', 'w', encoding='utf8').write(s)
c = open('📦️packages/🦀️rust/Cargo.toml', encoding='utf8').read()
c = c.replace('workspace = "../../../../../../../../.."\n', '').replace('rust-version.workspace = true', 'rust-version = "1.95"').replace('[lints]\nworkspace = true\n', '')
c = c.replace('serde_json = { workspace = true }', 'serde_json = { version = "1.0.149", features = ["raw_value", "float_roundtrip"] }')
eng = os.path.join(R, '⚙️engine', '📦️packages', '🦀️rust')
c = re.sub(r'path = "(\.\./[^"]+)"', lambda m: 'path = "' + os.path.normpath(os.path.join(eng, m.group(1))).replace(BACK, '/') + '"', c)
open('📦️packages/🦀️rust/Cargo.toml', 'w', encoding='utf8').write(c + '\n[workspace]\n')
