"""🧩 Split store close witnesses and pair preparation along existing owners."""
from pathlib import Path
import os

root = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine")
engine = root / "📥️lifted/🏪️store/🧯️close-host-drop-and-pair-merge/🦀️.rs"
entry = root / "📥️lifted/🏪️store/🦀️.rs"
close = root / "🧯️close/🦀️.rs"
close_impl = root / "🧯️close/📥️lifted/🏪️store/🦀️.rs"
core = root / "🧱️store-components/🦀️.rs"
bundle = root / "🧳️bundle/🦀️.rs"
manifest = root / "🧳️bundle/📦️packages/🦀️rust/Cargo.toml"
texts = {p: p.read_text() for p in (engine, entry, close, close_impl, core, bundle, manifest)}
s = texts[engine]
start = s.index("/// 🏁️ How a finished replay")
end = s.index("impl<P, Mutation> ArtifactStore", start)
enums = s[start:end]
s = s[:start] + s[end:]
start = s.index("    pub(super) fn resident_backings_terminal_is_empty(&self) -> bool {")
end = s.index("\n    }", start) + len("\n    }")
resident = s[start:end]
s = s[:start] + "    pub(super) fn resident_backings_terminal_is_empty(&self) -> bool { self.parts_ref().resident_backings_terminal_is_empty() }" + s[end:]
start = s.index("        let terminal =")
end = s.index("        assert!(terminal", start)
terminal = s[start:end]
s = s[:start] + "        let terminal = self.parts_ref().drop_terminal_is_empty();\n" + s[end:]
start = s.index("    /// 🪦️ Exact terminal-empty shallow-shell witness")
end = s.index("    fn drop(&mut self)", start)
s = s[:start] + "    /// 🪦️ Releases the terminal-empty store shell.\n" + s[end:]
start = s.index("        let ParsedDocumentText { envelope: foreign, snapshot }")
end = s.index("        let known:", start)
pair = s[start:end]
s = s[:start] + "        let events = semio_os_store_engine_bundle::persisted_pair_events::<P, Mutation>(pack, history).await?;\n" + s[end:]
texts[engine] = s
old = "pub use close_host_drop_and_pair_merge::{HistoryFinalization, SupersedeScope};"
assert texts[entry].count(old) == 1
texts[entry] = texts[entry].replace(old, "pub use semio_os_store_engine_core::{HistoryFinalization, SupersedeScope};")
texts[core] += "\n" + enums
close_text = texts[close]
anchor = "    /// 🧭️ Names which owned root keeps `owned_roots_terminal_is_empty` false.\n"
assert close_text.count(anchor) == 1
close_text = close_text.replace(anchor, "    /// 🪹️ Checks resident backing allocations before the store shell closes.\n    fn resident_backings_terminal_is_empty(&self) -> bool;\n    /// 🪦️ Checks the exact terminal-empty shell before its owned fields are released.\n    fn drop_terminal_is_empty(&self) -> bool;\n" + anchor)
texts[close] = close_text
s = texts[close_impl]
anchor = "    fn snapshot_read_leases_terminal_is_empty(&self) -> bool {\n"
assert s.count(anchor) == 1
body = resident.replace("    pub(super) fn resident_backings_terminal_is_empty", "    fn resident_backings_terminal_is_empty")
condition = terminal.replace("        let terminal = ", "        ").rstrip()
assert condition.endswith(";")
condition = condition[:-1]
condition = condition.replace("self.resident_backings_terminal_is_empty()", "self.resident_backings_terminal_is_empty()")
condition = condition.replace("self.factory_aliases_present()", "self.owners.factory_aliases_present()")
methods = body + "\n\n    fn drop_terminal_is_empty(&self) -> bool {\n" + condition + "\n    }\n\n"
s = s.replace(anchor, methods + anchor)
texts[close_impl] = s
helper = """
/// 📥️ Decodes a foreign persisted history and prepares its events in their original order.
pub async fn persisted_pair_events<P, Mutation>(pack: &[u8], history: semio_os_spr::HistoryLog) -> Result<Vec<semio_os_spr::MutationEnvelope>, VcsError>
where
    P: pack::snapshot::ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState + Clone,
    Mutation: semio_os_spr::StoreMutationFor<P> + Clone + semio_os_spr::ColdMutation<P>,
{
"""
helper += pair
helper += "        Ok(events)\n}\n"
texts[bundle] += "\n" + helper
s = texts[bundle]
imports = """use semio_os_store_text_io::text_format::{parse_decoded_document_spr, ParsedDocumentText};
use semio_os_store_replay::retire_shared_projection;
"""
offset = s.index("\nuse ") + 1
texts[bundle] = s[:offset] + imports + s[offset:]
s = texts[manifest]
anchor = "semio-framework-pack-json = "
assert s.count(anchor) == 1
i = s.index(anchor)
s = s[:i] + 'semio-framework-pack = { path = "../../../../../../../../🔨️modules/🎒️pack/📦️packages/🦀️rust" }\n' + s[i:]
texts[manifest] = s
for p, content in texts.items():
    assert p.read_text() != content
for p, content in texts.items():
    pending = p.with_name(p.name + ".pending")
    assert not pending.exists()
    pending.write_text(content)
for p in texts:
    p.with_name(p.name + ".pending").replace(p)
print("Refactored", len(texts), "files")
