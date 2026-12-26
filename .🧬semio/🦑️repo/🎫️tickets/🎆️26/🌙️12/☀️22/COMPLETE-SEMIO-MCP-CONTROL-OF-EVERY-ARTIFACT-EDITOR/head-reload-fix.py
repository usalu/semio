"""📇️ A stored pair that only differs in layout (an appended save, a written head) reseeds no guest; rerunnable, `--check`."""
import pathlib, sys

root = pathlib.Path("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules")
sync = root / "🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs"
routing = root / "🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs"
laws = root / "🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs"
edits = [
    (sync, """    fn same_history(stored: &[u8], expected: &[u8]) -> bool {""", """    pub fn same_history(stored: &[u8], expected: &[u8]) -> bool {"""),
    (sync, """    fn holds(prior: &FolderEvent, pack: &[u8], spr: &[u8], archive: Option<&[u8]>)""", """    /// 🧳️ Whether two stored archives hold the same members; their parent logs are compared with [`Self::same_history`].
    pub fn same_members(stored: Option<&[u8]>, expected: Option<&[u8]>) -> bool {
        match (stored, expected) {
            (Some(stored), Some(expected)) => stored == expected || matches!((Self::carrier(stored), Self::carrier(expected)), (Ok(stored), Ok(expected)) if stored.members == expected.members),
            (stored, expected) => stored.is_none() && expected.is_none(),
        }
    }
    fn holds(prior: &FolderEvent, pack: &[u8], spr: &[u8], archive: Option<&[u8]>)"""),
    (routing, """previous.0.pack != document.pack || previous.0.spr != document.spr || previous.1 != archive);""", """previous.0.pack != document.pack || !store::sync::FolderEventLogStorage::same_history(&previous.0.spr, &document.spr) || !store::sync::FolderEventLogStorage::same_members(previous.1.as_deref().map(Vec::as_slice), archive.as_deref().map(Vec::as_slice)));"""),
    (routing, """    drops: std::sync::atomic::AtomicU64,
    traps: std::sync::atomic::AtomicU64,
}""", """    drops: std::sync::atomic::AtomicU64,
    traps: std::sync::atomic::AtomicU64,
    loads: std::sync::atomic::AtomicU64,
}"""),
    (routing, """    fn trapped(&self) -> bool {""", """    /// 🔢️ The document loads the gateway started in a guest.
    pub fn loads(&self) -> u64 {
        self.loads.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn trapped(&self) -> bool {"""),
    (routing, """        if loading {
            self.loads.lock().unwrap_or_else(std::sync::PoisonError::into_inner).admit(""", """        #[cfg(all(not(target_arch = "wasm32"), feature = "testkit"))]
        if loading {
            self.heads.probe.loads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        if loading {
            self.loads.lock().unwrap_or_else(std::sync::PoisonError::into_inner).admit("""),
    (laws, """/// 🪤️ A guest that traps inside the background head read loses nothing""", """/// 🔂️ Saves appended to the stored log and heads written behind a command change its bytes, not its history: the guest that holds the
/// document is never loaded again.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_stored_head_or_an_appended_save_reloads_nothing() {
    let law = HeadLaw::open();
    law.commit(law.prepare(20), "reload-0");
    law.state();
    let loads = law.probe.loads();
    for round in 1..6 {
        law.commit(law.prepare(20 + 40 * round), &format!("reload-{round}"));
        law.stays_quiet();
        assert_eq!(law.state().1.as_array().map(Vec::len), Some(round as usize + 1));
        assert_eq!(law.probe.loads(), loads, "after edit {round}");
    }
    assert!(law.probe.reads() >= 1, "a head was read and written meanwhile");
}

/// 🪤️ A guest that traps inside the background head read loses nothing"""),
]
texts = {}
for path, old, new in edits:
    text = texts.setdefault(path, path.read_text())
    if new in text:
        continue
    assert text.count(old) == 1, (path.parent.name, old[:60], text.count(old))
    texts[path] = text.replace(old, new)
if "--check" not in sys.argv:
    for path, text in texts.items():
        path.write_text(text)
print("anchors hold" if "--check" in sys.argv else "applied")
