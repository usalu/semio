//! 🧪️ Isolated parity harness for XML diff composition.
use std::collections::HashMap;
#[derive(Clone, Debug, PartialEq, Eq)] enum XmlNode { Text { text: String }, Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> } }
#[derive(Clone, Debug, PartialEq, Eq)] struct XmlAttr { name: String, value: String }
#[derive(Clone, Debug, PartialEq, Eq)] enum XmlNodeDiff { Element(XmlElementDiff), Text { text: Option<String> }, Replace { node: Option<XmlNode> } }
#[derive(Clone, Debug, PartialEq, Eq, Default)] struct XmlElementDiff { name: Option<String>, attributes: Option<XmlAttributesDiff>, children: Option<XmlChildrenDiff> }
#[derive(Clone, Debug, PartialEq, Eq, Default)] struct XmlAttributesDiff { removed: Vec<String>, modified: Vec<XmlAttrModified>, added: Vec<XmlAttrAdded>, order: Vec<String> }
#[derive(Clone, Debug, PartialEq, Eq)] struct XmlAttrModified { name: String, value: String }
#[derive(Clone, Debug, PartialEq, Eq)] struct XmlAttrAdded { name: String, value: String }
#[derive(Clone, Debug, PartialEq, Eq, Default)] struct XmlChildrenDiff { removed: Vec<usize>, modified: Vec<XmlChildModified>, added: Vec<XmlChildAdded> }
#[derive(Clone, Debug, PartialEq, Eq)] struct XmlChildModified { index: usize, diff: XmlNodeDiff }
#[derive(Clone, Debug, PartialEq, Eq)] struct XmlChildAdded { index: usize, item: XmlNode }
fn apply_node_diff(node: &XmlNode, diff: &XmlNodeDiff) -> XmlNode {
    match (node, diff) {
        (_, XmlNodeDiff::Replace { node: Some(replacement) }) => replacement.clone(),
        (XmlNode::Text { text }, XmlNodeDiff::Text { text: replacement }) => XmlNode::Text { text: replacement.clone().unwrap_or_else(|| text.clone()) },
        (XmlNode::Element { name, attrs, children }, XmlNodeDiff::Element(diff)) => XmlNode::Element { name: diff.name.clone().unwrap_or_else(|| name.clone()), attrs: if let Some(change) = &diff.attributes { let mut values: HashMap<_,_> = attrs.iter().filter(|a| !change.removed.contains(&a.name)).map(|a| (a.name.clone(),a.value.clone())).collect(); for item in &change.modified { values.insert(item.name.clone(),item.value.clone()); } for item in &change.added { values.insert(item.name.clone(),item.value.clone()); } change.order.iter().map(|name| XmlAttr { name: name.clone(), value: values.remove(name).unwrap() }).collect() } else { attrs.clone() }, children: diff.children.as_ref().map_or_else(|| children.clone(), |change| apply_children(children, change)) },
        _ => node.clone(),
    }
}
fn apply_children(base: &[XmlNode], diff: &XmlChildrenDiff) -> Vec<XmlNode> {
    let mut result = base.to_vec();
    for edit in &diff.modified { result[edit.index] = apply_node_diff(&result[edit.index], &edit.diff); }
    let mut removed = diff.removed.clone(); removed.sort_unstable(); removed.dedup();
    for index in removed.iter().rev() { result.remove(*index); }
    let mut added = diff.added.clone(); added.sort_by_key(|item| item.index);
    for edit in added { result.insert(edit.index, edit.item); }
    result
}
mod dense { use super::*; /* DENSE */ pub(super) fn compose(a: XmlChildrenDiff,b: &XmlChildrenDiff) -> XmlChildrenDiff { absorb_children_rows(a,b) } }
mod sparse { use super::*; /* SPARSE */ pub(super) fn compose(a: XmlChildrenDiff,b: &XmlChildrenDiff) -> XmlChildrenDiff { absorb_children_rows(a,b) } }
#[cfg(test)] mod tests {
    use super::*;
    fn text(value: String) -> XmlNode { XmlNode::Text { text: value } }
    fn cases(length: usize, label: &str) -> Vec<XmlChildrenDiff> {
        let mut result = Vec::new();
        for state in 0..3usize.pow(length as u32) {
            let mut work = state; let mut removed = Vec::new(); let mut modified = Vec::new();
            for index in 0..length { match work % 3 { 1 => removed.push(index), 2 => modified.push(XmlChildModified { index, diff: if index % 2 == 0 { XmlNodeDiff::Text { text: Some(format!("{label}m{index}")) } } else { XmlNodeDiff::Replace { node: Some(text(format!("{label}r{index}"))) } } }), _ => {} } work /= 3; }
            for insertion in 0..=length-removed.len()+1 {
                let added = if insertion == length-removed.len()+1 { vec![] } else { vec![XmlChildAdded { index: insertion, item: text(format!("{label}add")) }] };
                result.push(XmlChildrenDiff { removed: removed.clone(), modified: modified.clone(), added });
            }
        }
        result
    }
    #[test] fn exhaustive_two_step_composition() {
        let mut count = 0;
        for length in 0..=3 {
            let base: Vec<_> = (0..length).map(|index| text(format!("base{index}"))).collect();
            for first in cases(length,"a") {
                let middle = apply_children(&base,&first);
                for second in cases(middle.len(),"b") {
                    let expected = apply_children(&middle,&second);
                    let old = dense::compose(first.clone(),&second);
                    let new = sparse::compose(first.clone(),&second);
                    assert_eq!(new, old, "composition base={base:?} d1={first:?} d2={second:?}");
                    assert_eq!(apply_children(&base,&new), expected, "materialization base={base:?} d1={first:?} d2={second:?} composed={new:?}");
                    count += 1;
                }
            }
        }
        println!("{count} valid two-step edits");
    }
    #[test] fn authored_addition_ordinals_and_follower_replacement() {
        let base = vec![text("base0".into()), text("base1".into()), text("follower".into())];
        let first = XmlChildrenDiff { removed: vec![1], modified: vec![], added: vec![XmlChildAdded { index: 3, item: text("late".into()) }, XmlChildAdded { index: 0, item: text("early".into()) }] };
        let second = XmlChildrenDiff { removed: vec![0], modified: vec![XmlChildModified { index: 3, diff: XmlNodeDiff::Text { text: Some("changed late".into()) } }, XmlChildModified { index: 2, diff: XmlNodeDiff::Text { text: Some("changed follower".into()) } }], added: vec![XmlChildAdded { index: 1, item: text("new".into()) }] };
        let old = dense::compose(first.clone(),&second); let new = sparse::compose(first.clone(),&second);
        assert_eq!(old,new); assert_eq!(apply_children(&base,&new),apply_children(&apply_children(&base,&first),&second));
    }
    #[test] fn high_sparse_indices_without_dense_allocation() {
        let k = 1_000_000_000_000usize;
        let first = XmlChildrenDiff { removed: vec![k], modified: vec![], added: vec![XmlChildAdded { index: k + 1, item: text("late".into()) }, XmlChildAdded { index: 0, item: text("early".into()) }] };
        let second = XmlChildrenDiff { removed: vec![0], modified: vec![XmlChildModified { index: k + 1, diff: XmlNodeDiff::Text { text: Some("changed".into()) } }], added: vec![] };
        let composed = sparse::compose(first,&second);
        assert_eq!(composed.added.len(),1); assert_eq!(composed.added[0].item,text("changed".into())); assert_eq!(composed.added[0].index,k);
    }
    #[test] fn nested_xml_materializes_exactly() {
        fn cell(value: &str) -> XmlNode { XmlNode::Element { name: "c".into(), attrs: vec![], children: vec![text(value.into())] } }
        fn value(value: &str) -> XmlNodeDiff { XmlNodeDiff::Element(XmlElementDiff { children: Some(XmlChildrenDiff { modified: vec![XmlChildModified { index: 0, diff: XmlNodeDiff::Text { text: Some(value.into()) } }], ..Default::default() }), ..Default::default() }) }
        fn xml(node: &XmlNode) -> String { match node { XmlNode::Text { text } => text.clone(), XmlNode::Element { name, children, .. } => format!("<{name}>{}</{name}>", children.iter().map(xml).collect::<String>()) } }
        let base = vec![cell("A"),cell("B")];
        let first = XmlChildrenDiff { removed: vec![], modified: vec![XmlChildModified { index: 1, diff: value("B1") }], added: vec![XmlChildAdded { index: 0, item: cell("N") }] };
        let second = XmlChildrenDiff { removed: vec![1], modified: vec![XmlChildModified { index: 2, diff: value("B2") }], added: vec![XmlChildAdded { index: 2, item: cell("C") }] };
        let expected = apply_children(&apply_children(&base,&first),&second);
        let old = dense::compose(first.clone(),&second); let new = sparse::compose(first,&second);
        assert_eq!(old,new); assert_eq!(apply_children(&base,&new),expected);
        let row = XmlNode::Element { name: "row".into(), attrs: vec![], children: expected };
        assert_eq!(xml(&row), "<row><c>N</c><c>B2</c><c>C</c></row>");
    }

    #[test] fn exhaustive_two_additions_per_step_for_small_bases() {
        fn extended(length: usize, label: &str) -> Vec<XmlChildrenDiff> {
            let mut result = cases(length,label);
            let bare: Vec<_> = result.iter().filter(|diff| diff.added.is_empty()).cloned().collect();
            for diff in bare {
                let size = length - diff.removed.len() + 2;
                for left in 0..size { for right in left+1..size {
                    let mut next = diff.clone();
                    next.added = vec![XmlChildAdded { index: right, item: text(format!("{label}right")) }, XmlChildAdded { index: left, item: text(format!("{label}left")) }];
                    result.push(next);
                } }
            }
            result
        }
        let mut count = 0;
        for length in 0..=2 {
            let base: Vec<_> = (0..length).map(|index| text(format!("base{index}"))).collect();
            for first in extended(length,"a") {
                let middle = apply_children(&base,&first);
                for second in extended(middle.len(),"b") {
                    let expected = apply_children(&middle,&second);
                    let old = dense::compose(first.clone(),&second); let new = sparse::compose(first.clone(),&second);
                    assert_eq!(new,old,"base={base:?} d1={first:?} d2={second:?}");
                    assert_eq!(apply_children(&base,&new),expected,"base={base:?} d1={first:?} d2={second:?}");
                    count += 1;
                }
            }
        }
        println!("{count} two-addition edit pairs");
    }


    #[test] fn duplicate_coordinates_preserve_the_existing_composition() {
        let repeated_removals = [vec![], vec![0, 0], vec![2, 0, 2]];
        let mut count = 0;
        for removed in repeated_removals {
            for first in 0..=4 {
                for second in 0..=4 {
                    let before = XmlChildrenDiff {
                        removed: removed.clone(),
                        added: vec![
                            XmlChildAdded { index: first, item: text("first".into()) },
                            XmlChildAdded { index: second, item: text("second".into()) },
                        ],
                        ..Default::default()
                    };
                    for index in 0..=7 {
                        let edit = XmlChildModified { index, diff: XmlNodeDiff::Text { text: Some("modified".into()) } };
                        for after in [
                            XmlChildrenDiff { modified: vec![edit], ..Default::default() },
                            XmlChildrenDiff { removed: vec![index], ..Default::default() },
                        ] {
                            assert_eq!(sparse::compose(before.clone(), &after), dense::compose(before.clone(), &after), "d1={before:?} d2={after:?}");
                            count += 1;
                        }
                    }
                }
            }
        }
        println!("{count} paired duplicate and unordered coordinate checks");
    }

    #[test] fn duplicate_at_large_position_can_clamp_without_dense_allocation() {
        let index = 1_000_000_000_000usize;
        let before = XmlChildrenDiff {
            added: vec![
                XmlChildAdded { index, item: text("first".into()) },
                XmlChildAdded { index, item: text("second".into()) },
            ],
            ..Default::default()
        };
        let after = XmlChildrenDiff {
            modified: vec![XmlChildModified { index: index - 1, diff: XmlNodeDiff::Text { text: Some("modified first".into()) } }],
            ..Default::default()
        };
        let composed = sparse::compose(before, &after);
        assert_eq!(composed.added[0].item, text("modified first".into()));
        assert_eq!(composed.added[1].item, text("second".into()));
    }
}
