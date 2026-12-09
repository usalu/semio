"""🧪️ Builds the Rust daemon crate as it was before this ticket next to the baseline engine of `baseline-engine.py`: reverts the ticket's edit, pins the workspace values, keeps the engine dependency relative (the baseline copy) and makes every other path dependency absolute. Usage: python baseline-daemon.py <replica-directory> (run inside the copy of `🏃️daemon`)."""
import os, re, sys
R = sys.argv[1]
BACK = chr(92)
p = '🦀️.rs'
s = open(p, encoding='utf8').read()
new = 'findings: replica.gate.findings(&origin).into_iter().chain(replica.torn.findings(&origin, now)).take(8).collect(),'
assert s.count(new) == 1
open(p, 'w', encoding='utf8').write(s.replace(new, 'findings: replica.gate.findings(&origin),'))
c = open('📦️packages/🦀️rust/Cargo.toml', encoding='utf8').read()
c = c.replace('workspace = "../../../../../../../../.."\n', '').replace('rust-version.workspace = true', 'rust-version = "1.95"').replace('[lints]\nworkspace = true\n', '')
c = c.replace('serde_json = { workspace = true }', 'serde_json = { version = "1.0.149", features = ["raw_value", "float_roundtrip"] }')
c = c.replace('semio-framework-schema-validator.workspace = true', 'semio-framework-schema-validator = { path = "C:/semio/🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🦀️rust" }')
home = os.path.join(R, '🏃️daemon', '📦️packages', '🦀️rust')
c = re.sub(r'path = "(\.\./[^"]+)"', lambda m: m.group(0) if '⚙️engine' in m.group(1) else 'path = "' + os.path.normpath(os.path.join(home, m.group(1))).replace(BACK, '/') + '"', c)
open('📦️packages/🦀️rust/Cargo.toml', 'w', encoding='utf8').write(c + '\n[workspace]\n')
