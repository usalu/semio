//! 🌿️ Borrowed sparse XML patch view.

use super::*;

/// 🌿️ Borrowed coordinate in a sparse effective XML tree.
#[derive(Clone, Copy)]
pub struct XmlPatchNode<'a> { node: &'a XmlNode, patch: Option<&'a XmlNodeDiff> }

/// 🌳️ Borrowed XML tree with sparse replacements and at most one insertion and removal per parent.
/// Construction synchronously validates and indexes the patch and copies only edited headers.
pub struct XmlPatchView<'a> {
    root: XmlPatchNode<'a>,
    modified: std::collections::HashMap<(usize, usize), &'a XmlNodeDiff>,
    headers: std::collections::HashMap<usize, XmlNode>,
}

impl<'a> XmlPatchView<'a> {
    /// 🌱️ Validates and indexes a sparse patch against its unchanged source tree.
    pub fn new(root: &'a XmlNode, patch: &'a XmlNodeDiff) -> MutationApplyResult<Self> {
        let mut modified = std::collections::HashMap::new();
        let mut headers = std::collections::HashMap::new();
        let mut pending = vec![(root, patch)];
        while let Some((node, diff)) = pending.pop() {
            match diff {
                XmlNodeDiff::Replace { node: Some(_) } => {},
                XmlNodeDiff::Replace { node: None } => return Err(MutationApplyError::new("mutation.apply.invalid-replacement", "a patch view requires a replacement node")),
                XmlNodeDiff::Text { .. } => return Err(MutationApplyError::new("mutation.apply.unsupported", "a patch view requires a replacement for text changes")),
                XmlNodeDiff::Element(element) => {
                    let XmlNode::Element { name, attrs, children } = node else { return Err(MutationApplyError::new("mutation.apply.kind-mismatch", "element diff targets a non-element node")) };
                    if let Some(attributes) = &element.attributes { validate_xml_attrs(attrs, attributes)?; }
                    let attributes_empty = element.attributes.as_ref().is_none_or(|value| value.removed.is_empty() && value.modified.is_empty() && value.added.is_empty() && value.order.is_empty());
                    if element.name.is_some() || !attributes_empty {
                        headers.insert(diff as *const XmlNodeDiff as usize, XmlNode::Element { name: element.name.clone().unwrap_or_else(|| name.clone()), attrs: element.attributes.as_ref().map_or_else(|| attrs.clone(), |attributes| apply_attrs_diff(attrs, attributes)), children: Vec::new() });
                    }
                    if let Some(changes) = &element.children {
                        if changes.removed.len() > 1 || changes.added.len() > 1 { return Err(MutationApplyError::new("mutation.apply.unsupported", "a patch view supports one insertion and removal per parent")); }
                        let removed = changes.removed.first().copied();
                        if removed.is_some_and(|index| index >= children.len()) { return Err(MutationApplyError::new("mutation.apply.missing-target", "child removal target does not exist")); }
                        let final_len = children.len().checked_sub(changes.removed.len()).and_then(|len| len.checked_add(changes.added.len())).ok_or_else(|| MutationApplyError::new("mutation.apply.invalid-index", "child count exceeds capacity"))?;
                        if changes.added.first().is_some_and(|added| added.index >= final_len) { return Err(MutationApplyError::new("mutation.apply.invalid-index", "child addition position is invalid")); }
                        for change in &changes.modified {
                            if change.index >= children.len() { return Err(MutationApplyError::new("mutation.apply.missing-target", "child modification target does not exist")); }
                            if removed == Some(change.index) { return Err(MutationApplyError::new("mutation.apply.conflicting-target", "child modification targets a removed node")); }
                            if modified.insert((diff as *const XmlNodeDiff as usize, change.index), &change.diff).is_some() { return Err(MutationApplyError::new("mutation.apply.duplicate-target", "child modification target is repeated")); }
                            pending.push((&children[change.index], &change.diff));
                        }
                    }
                },
            }
        }
        Ok(Self { root: Self::coordinate(root, Some(patch)), modified, headers })
    }

    fn coordinate(node: &'a XmlNode, patch: Option<&'a XmlNodeDiff>) -> XmlPatchNode<'a> {
        match patch { Some(XmlNodeDiff::Replace { node: Some(replacement) }) => XmlPatchNode { node: replacement, patch: None }, _ => XmlPatchNode { node, patch } }
    }

    /// 🌱️ Returns the effective root coordinate.
    pub fn root(&self) -> XmlPatchNode<'a> { self.root }

    /// 🏷️ Borrows the effective header and reports the effective child count.
    /// Edited headers contain no children; traverse them with `child` and the returned count.
    pub fn header(&self, node: XmlPatchNode<'a>) -> (&XmlNode, Option<usize>) {
        let XmlNode::Element { children, .. } = node.node else { return (node.node, None) };
        let changes = match node.patch { Some(XmlNodeDiff::Element(element)) => element.children.as_ref(), _ => None };
        let header = node.patch.and_then(|diff| self.headers.get(&(diff as *const XmlNodeDiff as usize))).unwrap_or(node.node);
        (header, Some(changes.map_or(children.len(), |changes| children.len() - changes.removed.len() + changes.added.len())))
    }

    /// 🌿️ Resolves one effective child without copying its subtree.
    pub fn child(&self, node: XmlPatchNode<'a>, index: usize) -> Option<XmlPatchNode<'a>> {
        let XmlNode::Element { children, .. } = node.node else { return None };
        let changes = match node.patch { Some(XmlNodeDiff::Element(element)) => element.children.as_ref(), _ => None };
        let Some(changes) = changes else { return children.get(index).map(|child| Self::coordinate(child, None)) };
        let len = children.len() - changes.removed.len() + changes.added.len();
        if index >= len { return None; }
        if let Some(added) = changes.added.first() { if index == added.index { return Some(Self::coordinate(&added.item, None)); } }
        let mut base = index.checked_sub(usize::from(changes.added.first().is_some_and(|added| index > added.index)))?;
        if changes.removed.first().is_some_and(|removed| base >= *removed) { base = base.checked_add(1)?; }
        let child = children.get(base)?;
        let diff = self.modified.get(&(node.patch? as *const XmlNodeDiff as usize, base)).copied();
        Some(Self::coordinate(child, diff))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attr(name: &str, value: &str) -> XmlAttr { XmlAttr { name: name.into(), value: value.into() } }
    fn text(value: &str) -> XmlNode { XmlNode::Text { text: value.into() } }
    fn element(name: &str, attrs: Vec<XmlAttr>, children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name: name.into(), attrs, children } }
    fn node_diff(children: XmlChildrenDiff) -> XmlNodeDiff { XmlNodeDiff::Element(XmlElementDiff { children: Some(children), ..Default::default() }) }
    fn materialize<'a>(view: &XmlPatchView<'a>, node: XmlPatchNode<'a>) -> XmlNode {
        let (header, count) = view.header(node);
        let mut result = header.clone();
        if let (XmlNode::Element { children, .. }, Some(count)) = (&mut result, count) {
            *children = (0..count).map(|index| materialize(view, view.child(node, index).unwrap())).collect();
            assert!(view.child(node, count).is_none());
        }
        result
    }

    #[test]
    fn insertion_and_narrow_header_match_real_xml_diff_application() {
        let successor = element("c", vec![attr("r", "C1"), attr("t", "s"), attr("xmlns:x", "urn:old")], vec![element("v", vec![], vec![text("1")]), element("x:note", vec![], vec![text("payload")])]);
        let base = element("row", vec![], vec![element("c", vec![], vec![]), successor]);
        let attributes = XmlAttributesDiff { removed: vec!["r".into()], modified: vec![XmlAttrModified { name: "xmlns:x".into(), value: "urn:new".into() }], order: vec!["t".into(), "xmlns:x".into()], ..Default::default() };
        let changes = XmlChildrenDiff { removed: vec![], modified: vec![XmlChildModified { index: 1, diff: XmlNodeDiff::Element(XmlElementDiff { name: Some("s:c".into()), attributes: Some(attributes), children: None }) }], added: vec![XmlChildAdded { index: 1, item: element("c", vec![attr("r", "B1")], vec![]) }] };
        let XmlNode::Element { children: original, .. } = &base else { unreachable!() };
        let expected = element("row", vec![], changes.apply_children(original).unwrap());
        let patch = node_diff(changes);
        let view = XmlPatchView::new(&base, &patch).unwrap();
        assert_eq!(materialize(&view, view.root()), expected);
        let successor = view.child(view.root(), 2).unwrap();
        let (header, count) = view.header(successor);
        let XmlNode::Element { name, attrs, children } = header else { unreachable!() };
        assert_eq!(name, "s:c");
        assert_eq!(attrs.iter().map(|attribute| (&*attribute.name, &*attribute.value)).collect::<Vec<_>>(), vec![("t", "s"), ("xmlns:x", "urn:new")]);
        assert!(children.is_empty()); assert_eq!(count, Some(2));
        let child = view.child(successor, 0).unwrap();
        let XmlNode::Element { children, .. } = &original[1] else { unreachable!() };
        assert!(std::ptr::eq(view.header(child).0, &children[0]));
    }

    #[test]
    fn insertion_removal_and_unsorted_modifications_preserve_physical_order() {
        let base = element("row", vec![], vec![text("a"), text("b"), text("c"), text("d")]);
        let XmlNode::Element { children, .. } = &base else { unreachable!() };
        for removed in 0..4 {
            for added in 0..4 {
                let other = if removed == 3 { 2 } else { 3 };
                let change = XmlChildrenDiff { removed: vec![removed], modified: vec![XmlChildModified { index: other, diff: XmlNodeDiff::Replace { node: Some(text("changed")) } }], added: vec![XmlChildAdded { index: added, item: text("added") }] };
                let expected = element("row", vec![], change.apply_children(children).unwrap());
                let patch = node_diff(change);
                let view = XmlPatchView::new(&base, &patch).unwrap();
                assert_eq!(materialize(&view, view.root()), expected);
            }
        }
        let patch = node_diff(XmlChildrenDiff { modified: vec![XmlChildModified { index: 3, diff: XmlNodeDiff::Replace { node: Some(text("x")) } }, XmlChildModified { index: 0, diff: XmlNodeDiff::Replace { node: Some(text("y")) } }], ..Default::default() });
        let view = XmlPatchView::new(&base, &patch).unwrap();
        let XmlNodeDiff::Element(change) = &patch else { unreachable!() };
        assert_eq!(materialize(&view, view.root()), element("row", vec![], change.children.as_ref().unwrap().apply_children(children).unwrap()));
    }

    #[test]
    fn rejects_invalid_attribute_and_child_changes() {
        let base = element("c", vec![attr("r", "C1")], vec![text("x")]);
        let invalid = XmlNodeDiff::Element(XmlElementDiff { attributes: Some(XmlAttributesDiff { removed: vec!["missing".into()], ..Default::default() }), ..Default::default() });
        assert!(XmlPatchView::new(&base, &invalid).is_err());
        let invalid = node_diff(XmlChildrenDiff { modified: vec![XmlChildModified { index: 0, diff: XmlNodeDiff::Replace { node: Some(text("a")) } }, XmlChildModified { index: 0, diff: XmlNodeDiff::Replace { node: Some(text("b")) } }], ..Default::default() });
        assert!(XmlPatchView::new(&base, &invalid).is_err());
        assert!(XmlPatchView::new(&base, &XmlNodeDiff::Replace { node: None }).is_err());
        assert!(XmlPatchView::new(&base, &XmlNodeDiff::Text { text: Some("x".into()) }).is_err());
        let replacement = XmlNodeDiff::Replace { node: Some(text("replacement")) };
        let view = XmlPatchView::new(&base, &replacement).unwrap();
        assert_eq!(view.header(view.root()), (&text("replacement"), None));
        let invalid = node_diff(XmlChildrenDiff { removed: vec![0, 0], ..Default::default() });
        assert!(XmlPatchView::new(&base, &invalid).is_err());
    }
}
