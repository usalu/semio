//! 📚️ SpreadsheetML shared-string child selection.

use super::{element_matches, namespace_scope_view};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚶️ Visits only direct strings in the shared table's own namespace.
pub fn visit_shared_string_entries<'a>(root: &'a XmlNode, scope: &[(String, String)], namespace: &str, mut visit: impl FnMut(&'a XmlNode) -> Result<(), String>) -> Result<usize, String> {
    let XmlNode::Element { children, .. } = root else { return Err("shared string table is not an element".into()) };
    let mut count = 0;
    for entry in children {
        if element_matches(entry, &namespace_scope_view(scope, entry), &[namespace], "si")? {
            visit(entry)?;
            count += 1;
        }
    }
    Ok(count)
}
