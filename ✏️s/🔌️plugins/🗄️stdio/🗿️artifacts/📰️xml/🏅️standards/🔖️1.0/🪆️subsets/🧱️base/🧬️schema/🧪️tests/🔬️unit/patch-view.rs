//! 🌿️ Regression laws for the public XML patch projection.

use crate::schema::{diff::{XmlAttrModified, XmlAttributesDiff, XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff, XmlPatchNode, XmlPatchView}, snapshot::{XmlAttr, XmlNode}};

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
