#!/usr/bin/env python3
"""🪟️ Design B, guest side of the history list: a windowed store holds only its load window, so the whole history list is
refused with history.windowed (the gateway loads the whole log once and repeats); delta patches of new edits, state reads
and new edits stay as they are.
apply.py [--check] [--root <tree>]; needs window-guest; usable more than once."""
import json, pathlib, sys
check = '--check' in sys.argv
root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1] if '--root' in sys.argv else '/Users/ueli/Documents/semio/.cache/native-mcp/store-b')
RENDER = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render'
VIEW = RENDER / '📥️staging/📜️history-view'
texts = {}
def read(path):
    if path not in texts:
        texts[path] = path.read_text(encoding='utf8') if path.exists() else ''
    return texts[path]
def sub(path, old, new):
    text = read(path)
    if new in text: return
    assert text.count(old) == 1, (path.name, old[:90], text.count(old))
    texts[path] = text.replace(old, new)

M = VIEW / '🦀️.rs'
sub(M, '''    pub async fn history_patch(&mut self, snapshot: bool) -> Result<HistoryPatch, Fault> {
        self.refresh_cache().await?;
''', '''    pub async fn history_patch(&mut self, snapshot: bool) -> Result<HistoryPatch, Fault> {
        if let Some(refusal) = history_list_refusal(snapshot, self.stores.store.history_windowed()) {
            return Err(refusal);
        }
        self.refresh_cache().await?;
''')
if 'fn history_list_refusal' not in read(M):
    texts[M] = read(M).rstrip('\n') + '''

/// 🪟️ The refusal of the whole history list (`snapshot`) by a store loaded from a window: it would list only the window.
/// A delta patch carries the rows a change touched and is never refused.
pub(crate) fn history_list_refusal(snapshot: bool, windowed: bool) -> Option<Fault> {
    (snapshot && windowed).then(|| store::VcsError::HistoryWindowed.into_fault())
}

#[cfg(test)]
#[path = "🧪️tests/🪟️window-refusal/🦀️.rs"]
mod window_refusal_laws;
'''
T = VIEW / '🧪️tests/🪟️window-refusal'
CASES = [
    {"name": "the list of a whole store", "read": "list", "windowed": False, "refusal": None},
    {"name": "the list of a windowed store", "read": "list", "windowed": True, "refusal": "history.windowed"},
    {"name": "a change of a whole store", "read": "delta", "windowed": False, "refusal": None},
    {"name": "a change of a windowed store", "read": "delta", "windowed": True, "refusal": None},
]
for path, text in {
    T / '🔣️.json': '[\n' + ',\n'.join('  ' + json.dumps(case) for case in CASES) + '\n]\n',
    T / '🦀️.rs': '''/// 🪟️ LAW: only the whole history list of a windowed store is refused, with the code the gateway answers by loading the whole
/// log.
#[test]
fn only_the_whole_list_of_a_window_is_refused() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("cases");
    for case in cases.as_array().expect("cases") {
        let refusal = super::history_list_refusal(case["read"] == "list", case["windowed"] == true);
        assert_eq!(refusal.map(|fault| fault.code.0.to_string()), case["refusal"].as_str().map(str::to_string), "{}", case["name"]);
    }
}
''',
}.items():
    read(path)
    texts[path] = text
MANIFEST = RENDER / '📦️packages/🦀️rust/Cargo.toml'
if '\nserde_json' not in read(MANIFEST).split('[dev-dependencies]')[1]:
    sub(MANIFEST, '[dev-dependencies]\n', '[dev-dependencies]\nserde_json = { workspace = true }\n')
for path, text in texts.items():
    if text != (path.read_text(encoding='utf8') if path.exists() else ''):
        print('would write' if check else 'wrote', path.relative_to(root))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding='utf8')
