from pathlib import Path
from difflib import unified_diff

root = Path(__file__).resolve().parents[7]
view_path = Path("🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs")
retire_path = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🖼️view-retirement/🦀️.rs")
test_path = Path("🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️window-view-context/🦀️.rs")
def replace(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new)
original = (root / view_path).read_text()
s = original
s = replace(s, '    pub focused_window_id: Option<String>,', '''    pub focused_window_id: Option<String>,
    /// 🕰️ Session-local live Window instance ids, most recently focused first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub recent_window_ids: Vec<String>,''')
s = replace(s, 'tree_windows, window_id, window_instances } = self;', 'tree_windows, window_id, window_instances, recent_window_ids } = self;')
s = replace(s, 'bytes += std::mem::size_of_val(tree_windows.as_slice()) + std::mem::size_of_val(window_instances.as_slice());', 'bytes += std::mem::size_of_val(tree_windows.as_slice()) + std::mem::size_of_val(window_instances.as_slice()) + std::mem::size_of_val(recent_window_ids.as_slice());\n        values += recent_window_ids.len();\n        bytes += recent_window_ids.iter().map(String::len).sum::<usize>();')
s = replace(s, '            focused_window_id: None,\n            window_instances:', '            focused_window_id: None,\n            recent_window_ids: Vec::new(),\n            window_instances:')
s = replace(s, 'tree_windows, window_id: _, window_instances } = self;', 'tree_windows, window_id: _, window_instances, recent_window_ids } = self;')
s = replace(s, 'tree_windows: host_tree, window_id: _, window_instances: host_instances } = host;', 'tree_windows: host_tree, window_id: _, window_instances: host_instances, recent_window_ids: host_recent } = host;')
s = replace(s, '            && window_instances == host_instances', '            && window_instances == host_instances\n            && recent_window_ids == host_recent')
needle = '    /// 🔗️ Whether this view already is the projection'
selection = '''    /// 🕰️ Finds the most recently focused live window of one kind, or its sole unambiguous instance.
    pub fn recent_window_of_kind(&self, kind: &str) -> Option<&ViewWindowInstance> {
        if self.window_instances.len() > 64 || self.recent_window_ids.len() > 64 { return None; }
        for (index, window) in self.window_instances.iter().enumerate() {
            if self.window_instances[..index].iter().any(|other| other.id == window.id) { return None; }
        }
        for (index, id) in self.recent_window_ids.iter().enumerate() {
            if self.recent_window_ids[..index].contains(id) || !self.window_instances.iter().any(|window| &window.id == id) { return None; }
        }
        for id in &self.recent_window_ids {
            if let Some(window) = self.window_instances.iter().find(|window| &window.id == id && window.window_kind_id == kind) { return Some(window); }
        }
        let mut candidates = self.window_instances.iter().filter(|window| window.window_kind_id == kind);
        let only = candidates.next()?;
        candidates.next().is_none().then_some(only)
    }

'''
s = replace(s, needle, selection + needle)
view_new = s
original_retire = (root / retire_path).read_text()
s = original_retire
s = replace(s, 'tree_viewport_rows: _, tree_windows, window_id, window_instances,', 'tree_viewport_rows: _, tree_windows, window_id, window_instances, recent_window_ids,')
s = replace(s, 'let rows = tree_windows.len().checked_add(window_instances.len())?;', 'let rows = tree_windows.len().checked_add(window_instances.len())?.checked_add(recent_window_ids.len())?;')
s = replace(s, 'release = release.checked_add(window_instances.capacity().checked_mul(size_of::<ViewWindowInstance>())?)?;', 'release = release.checked_add(window_instances.capacity().checked_mul(size_of::<ViewWindowInstance>())?)?;\n    release = release.checked_add(recent_window_ids.capacity().checked_mul(size_of::<String>())?)?;\n    for id in recent_window_ids { release = release.checked_add(id.capacity())?; }')
retire_new = s
original_test = (root / test_path).read_text()
test_new = original_test + '''
/// 🕰️ The reference window follows live per-session focus and never guesses among split peers.
#[test]
fn recent_window_reference_uses_only_unambiguous_live_instances() {
    let input = serde_json::json!({"locale":"en","terminology":"native","windowInstances":[{"id":"p1","windowKindId":"plan"},{"id":"p2","windowKindId":"plan"},{"id":"s","windowKindId":"sheet"}],"recentWindowIds":["s","p2","p1"]});
    let view = Retiring::new(serde_json::from_value::<ViewModel>(input.clone()).unwrap());
    assert_eq!(view.recent_window_of_kind("plan").map(|window| window.id.as_str()), Some("p2"));
    let projection = Retiring::new(view.for_window_instance("s").unwrap());
    assert_eq!(projection.recent_window_ids, view.recent_window_ids);
    let mut ambiguous = input.clone(); ambiguous["recentWindowIds"] = serde_json::json!([]);
    let ambiguous = Retiring::new(serde_json::from_value::<ViewModel>(ambiguous).unwrap());
    assert!(ambiguous.recent_window_of_kind("plan").is_none());
    let mut stale = input.clone(); stale["recentWindowIds"] = serde_json::json!(["closed"]);
    let stale = Retiring::new(serde_json::from_value::<ViewModel>(stale).unwrap());
    assert!(stale.recent_window_of_kind("plan").is_none());
    let mut sole = input; sole["windowInstances"] = serde_json::json!([{"id":"p1","windowKindId":"plan"},{"id":"s","windowKindId":"sheet"}]); sole["recentWindowIds"] = serde_json::json!(["s"]);
    let sole = Retiring::new(serde_json::from_value::<ViewModel>(sole).unwrap());
    assert_eq!(sole.recent_window_of_kind("plan").map(|window| window.id.as_str()), Some("p1"));
}
'''
patch = []
for path, before, after in [(view_path, original, view_new), (retire_path, original_retire, retire_new), (test_path, original_test, test_new)]:
    patch.extend(unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile="a/"+str(path), tofile="b/"+str(path)))
Path(__file__).with_name("bim-recent-native.patch").write_text("".join(patch))
