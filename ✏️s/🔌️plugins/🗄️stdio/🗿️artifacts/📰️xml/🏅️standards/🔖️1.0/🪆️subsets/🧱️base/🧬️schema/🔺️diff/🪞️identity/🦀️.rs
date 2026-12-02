//! 🪞️ Equality between a borrowed source document and the result of a sparse patch.

use super::*;

impl XmlDiff {
    /// 🔍️ Checks whether a valid patch leaves the document's exact XML structure unchanged.
    pub fn preserves_document(&self, base: &XmlDocument) -> MutationApplyResult<bool> {
        self.validate_document(base)?;
        if self.declaration.as_ref().is_some_and(|value| value != &base.declaration)
            || self.doctype.as_ref().is_some_and(|value| value != &base.doctype)
            || self.prolog.as_ref().is_some_and(|value| value != &base.prolog)
            || self.epilog.as_ref().is_some_and(|value| value != &base.epilog)
        {
            return Ok(false);
        }
        Ok(match &self.root {
            None => true,
            Some(XmlNodeDiff::Replace { node }) => node == &base.root,
            Some(change) => base.root.as_ref().is_some_and(|node| node_after_matches(node, Some(change), node)),
        })
    }
}

fn node_after_matches(base: &XmlNode, diff: Option<&XmlNodeDiff>, expected: &XmlNode) -> bool {
    match (base, diff, expected) {
        (_, None, _) => std::ptr::eq(base, expected) || base == expected,
        (_, Some(XmlNodeDiff::Replace { node }), _) => node.as_ref() == Some(expected),
        (XmlNode::Text { text }, Some(XmlNodeDiff::Text { text: change }), XmlNode::Text { text: expected }) => {
            change.as_ref().unwrap_or(text) == expected
        }
        (
            XmlNode::Element { name, attrs, children },
            Some(XmlNodeDiff::Element(change)),
            XmlNode::Element { name: expected_name, attrs: expected_attrs, children: expected_children },
        ) => {
            change.name.as_ref().unwrap_or(name) == expected_name
                && change.attributes.as_ref().map_or_else(|| attrs == expected_attrs, |change| apply_attrs_diff(attrs, change) == *expected_attrs)
                && change.children.as_ref().map_or_else(
                    || std::ptr::eq(children, expected_children) || children == expected_children,
                    |change| children_after_match(children, change, expected_children),
                )
        }
        _ => false,
    }
}

fn children_after_match(base: &[XmlNode], diff: &XmlChildrenDiff, expected: &[XmlNode]) -> bool {
    if base.len() - diff.removed.len() + diff.added.len() != expected.len() {
        return false;
    }
    if diff.removed.is_empty() && diff.added.is_empty() && std::ptr::eq(base, expected) {
        return diff.modified.iter().all(|edit| node_after_matches(&base[edit.index], Some(&edit.diff), &base[edit.index]));
    }
    let mut removed = diff.removed.clone();
    removed.sort_unstable();
    let mut added: Vec<_> = diff.added.iter().enumerate().map(|(ordinal, edit)| (edit.index, ordinal)).collect();
    added.sort_unstable();
    let mut modified: Vec<_> = diff.modified.iter().collect();
    modified.sort_unstable_by_key(|edit| edit.index);
    let origins = SparseChildOrigins { base_len: base.len(), removed: &removed, added: &added };
    expected.iter().enumerate().all(|(index, expected)| {
        match origins.origin(index) {
            Some(ChildOrigin::Added(ordinal)) => &diff.added[ordinal].item == expected,
            Some(ChildOrigin::Base(origin)) => {
                let edit = modified.binary_search_by_key(&origin, |edit| edit.index).ok().map(|at| &modified[at].diff);
                node_after_matches(&base[origin], edit, expected)
            }
            None => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_exact_identity_after_a_balanced_child_splice() {
        let first = XmlNode::Text { text: "first".into() };
        let second = XmlNode::Text { text: "second".into() };
        let base = XmlDocument { root: Some(XmlNode::Element { name: "row".into(), attrs: vec![], children: vec![first.clone(), second] }), ..Default::default() };
        let patch = |index| XmlDiff { root: Some(XmlNodeDiff::Element(XmlElementDiff {
            children: Some(XmlChildrenDiff { removed: vec![0], added: vec![XmlChildAdded { index, item: first.clone() }], ..Default::default() }),
            ..Default::default()
        })), ..Default::default() };
        assert!(patch(0).preserves_document(&base).unwrap());
        assert!(!patch(1).preserves_document(&base).unwrap());
        assert!(patch(2).preserves_document(&base).is_err());
    }
}
