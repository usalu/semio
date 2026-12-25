F = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs"
E = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/"
edit(F, """    /// 📍️ The position the host filed under `node_key` for a value that is not a window, releasing whatever the request held.
    pub fn requested_end(&self, node_key: &str) -> usize {""", """    /// 🔭️ The first row beyond what the host asks of `node_key`, zero without a request; the request stays held.
    pub fn requested_end(&self, node_key: &str) -> usize {""")
edit(F, """    /// 📍️ Takes a position the host filed as a request of its own, releasing the rows it held.""", """    /// 📍️ The position the host filed under `node_key` for a value that is not a window, releasing whatever the request held.""")
r = E + "🗺️sheet-view/🦀️.rs"
edit(r, """    let child = |node: &XmlNode, name: &str| match node {
        XmlNode::Element { children, .. } => children.iter().find(|child| matches!(child, XmlNode::Element { name: own, .. } if own.rsplit(':').next() == Some(name))),
        _ => None,
    };
""", """    fn child<'a>(node: &'a XmlNode, name: &str) -> Option<&'a XmlNode> {
        match node {
            XmlNode::Element { children, .. } => children.iter().find(|child| matches!(child, XmlNode::Element { name: own, .. } if own.rsplit(':').next() == Some(name))),
            _ => None,
        }
    }
""")
r = E + "🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs"
edit(r, "selection::{grid_extent, reached_extent};", "selection::{grid_extent, reached_extent, sheet_extent};")
edit(r, "summary: selection_summary::CAPABILITY, extent: base_extent,", "summary: selection_summary::CAPABILITY, extent: sheet_extent((used_rows, used_column), layout),")
