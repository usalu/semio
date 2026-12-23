"""🧷 Adds `history_head_edit_id` to the kernel history and the facade; the MCP gateway already calls it. Rebuilds the whole framework, so run it right before the shared build. Usage: python3 apply-history-head.py"""
KERNEL = "🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs"
FACADE = "🧰️framework/📦️packages/🦀️rust/🦀️.rs"
FUNCTION = '''/// 🧷️ The id of the edit a document's history stands on: the applied row with an edit and the highest sequence, in any row
/// order; empty when no edit is applied. Rows are `(seq, edit id, applied)`.
/// @see ../../../🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json
pub fn history_head_edit_id<'a>(rows: impl IntoIterator<Item = (u64, Option<&'a str>, bool)>) -> String {
    rows.into_iter().filter_map(|(seq, edit_id, applied)| edit_id.filter(|_| applied).map(|edit_id| (seq, edit_id))).max_by_key(|(seq, _)| *seq).map(|(_, edit_id)| edit_id.to_owned()).unwrap_or_default()
}

'''
kernel, facade = (open(path, encoding="utf-8").read() for path in (KERNEL, FACADE))
if "fn history_head_edit_id" not in kernel:
    anchor = "impl HistoryEntry {\n"
    assert kernel.count(anchor) == 1
    open(KERNEL, "w", encoding="utf-8").write(kernel.replace(anchor, FUNCTION + anchor))
if "history_head_edit_id" not in facade:
    anchor = "pub use semio_framework_kernel_history::{FRAMEWORK_FAULT_NOTICE_LABELS,"
    assert anchor in facade
    open(FACADE, "w", encoding="utf-8").write(facade.replace(anchor, "pub use semio_framework_kernel_history::{history_head_edit_id, FRAMEWORK_FAULT_NOTICE_LABELS,"))
print("applied")
