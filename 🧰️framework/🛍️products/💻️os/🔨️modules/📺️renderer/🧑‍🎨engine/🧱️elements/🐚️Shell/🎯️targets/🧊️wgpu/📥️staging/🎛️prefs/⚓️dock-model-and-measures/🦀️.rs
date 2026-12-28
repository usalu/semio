//! 🎛️ `shell-prefs` staging of `dock-model-and-measures`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellLifecycle
//#region 🧭️PanelAnchorModel
/// 🧭️ One node of an anchor's tab tree — a leaf when `children` is empty, otherwise a collapsible
/// branch, the Rust twin of React's `PanelTabNode` (`🧭️PanelTabBar/🟦️.tsx`). A leaf's `id` is the
/// panel surface id whose retained document the open panel paints.
#[derive(Clone, Debug, PartialEq)]
pub struct DockTabNode {
    pub id: String,
    pub label: String,
    pub icon_id: String,
    pub order: i32,
    pub children: Vec<DockTabNode>,
}

impl DockTabNode {
    pub fn leaf(id: impl Into<String>, label: impl Into<String>, icon_id: impl Into<String>, order: i32) -> Self {
        Self { id: id.into(), label: label.into(), icon_id: icon_id.into(), order, children: Vec::new() }
    }

    pub fn branch(id: impl Into<String>, label: impl Into<String>, icon_id: impl Into<String>, order: i32, children: Vec<DockTabNode>) -> Self {
        Self { id: id.into(), label: label.into(), icon_id: icon_id.into(), order, children }
    }

    pub fn is_branch(&self) -> bool {
        !self.children.is_empty()
    }

    /// 📱 Visible levels of the selected branch in stable display order.
    pub fn mobile_rows<'a>(mut tabs: &'a [Self], path: &[String]) -> Vec<Vec<&'a Self>> {
        let mut rows = Vec::new();
        while !tabs.is_empty() {
            let mut row: Vec<_> = tabs.iter().collect();
            row.sort_by_key(|tab| tab.order);
            let active = path.get(rows.len());
            rows.push(row);
            let Some(node) = active.and_then(|id| tabs.iter().find(|node| &node.id == id)) else { break };
            tabs = &node.children;
        }
        rows
    }

    /// ⌨️ Move keyboard focus off the consumed pager only for its intended row and page.
    pub fn focus_mobile_page(focus: &mut Option<String>, depth: usize, start: usize, first: &str) {
        if focus.as_ref().is_some_and(|id| id.starts_with("shell.panel.page.mobile.") && *id == format!("shell.panel.page.mobile.{depth}.{start}")) {
            *focus = Some(first.to_owned());
        }
    }

    /// 📑 Keep the selected tab visible until the user explicitly advances the row.
    pub fn mobile_page(width: f32, unit: f32, len: usize, active: usize, requested: Option<usize>) -> (usize, usize, Option<usize>) {
        let capacity = ((width / unit.max(1.0)).floor() as usize).max(2);
        if len <= capacity { return (0, len, None); }
        let size = capacity - 1;
        let index = requested.filter(|start| *start < len).unwrap_or(active.min(len - 1));
        let start = index / size * size;
        let count = size.min(len - start);
        (start, count, Some((start + count) % len))
    }

    pub fn contains(&self, id: &str) -> bool {
        self.id == id || self.children.iter().any(|child| child.contains(id))
    }
}

//#endregion 🧭️PanelAnchorModel
//#endregion ShellLifecycle

