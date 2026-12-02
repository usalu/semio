//! 🪞️ Draft equality check for a validated XML patch and its borrowed predecessor.

fn patch_preserves_document(base: &XmlDocument, diff: &XmlDiff) -> MutationApplyResult<bool> {
    diff.validate_document(base)?;
    if diff.declaration.as_ref().is_some_and(|value| value != &base.declaration)
        || diff.doctype.as_ref().is_some_and(|value| value != &base.doctype)
        || diff.prolog.as_ref().is_some_and(|value| value != &base.prolog)
        || diff.epilog.as_ref().is_some_and(|value| value != &base.epilog)
    {
        return Ok(false);
    }
    Ok(match &diff.root {
        None => true,
        Some(XmlNodeDiff::Replace { node }) => node == &base.root,
        Some(change) => base.root.as_ref().is_some_and(|node| node_after_matches(node, Some(change), node)),
    })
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
