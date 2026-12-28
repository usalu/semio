//! 👁️ Viewer selection over visible sheets in physical workbook order.

/// 📋 Lists visible physical indexes, refusing a mismatched projection.
pub fn visible_indices(visible: &[bool], count: usize) -> Vec<usize> {
    if visible.len() != count { return Vec::new(); }
    visible.iter().enumerate().filter_map(|(index, visible)| visible.then_some(index)).collect()
}

/// 🧭 Resolves a visible pin, navigator selection or physical active tab.
pub fn resolve(index: &[(String, String)], visible: &[bool], pin: Option<&str>, navigator: Option<&str>, fallback: Option<usize>) -> Option<usize> {
    if index.len() != visible.len() { return None; }
    let position = |id: &str| index.iter().enumerate().find_map(|(position, (relationship, _))| (visible[position] && relationship == id).then_some(position));
    pin.and_then(position).or_else(|| navigator.and_then(position)).or_else(|| fallback.filter(|position| visible.get(*position) == Some(&true))).or_else(|| visible.iter().position(|visible| *visible))
}
