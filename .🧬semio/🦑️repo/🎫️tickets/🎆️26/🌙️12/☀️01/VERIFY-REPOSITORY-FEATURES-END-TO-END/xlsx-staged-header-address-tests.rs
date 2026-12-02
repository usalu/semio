#[cfg(test)] mod tests {
    use super::*; use cell_address::*; use xml_edits::*;
    fn attr(name: &str,value: &str) -> XmlAttr { XmlAttr { name:name.into(),value:value.into() } }
    fn el(name: &str,attrs: Vec<XmlAttr>,children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name:name.into(),attrs,children } }
    fn text(value: &str) -> XmlNode { XmlNode::Text { text:value.into() } }
    fn shared() -> XmlNode { el("c",vec![attr("t","s")],vec![el("v",vec![],vec![text("1")])]) }
    fn successor() -> XmlNode { el("c",vec![attr("t","s"),attr("xmlns:x","urn:old"),attr("r","C1")],vec![el("v",vec![],vec![text("1")]),el("x:note",vec![],vec![text("payload")])]) }
    fn base() -> XmlNode { el("worksheet",vec![attr("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![el("sheetData",vec![],vec![el("row",vec![],vec![shared(),successor()])])]) }
    fn snapshot(value: &str) -> XlsxSnapshot { XlsxSnapshot { opc:true,xml_parts:vec![XmlPart { document:Document { root:Some(el("sst",vec![attr("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![el("si",vec![],vec![text("zero")]),el("si",vec![],vec![text(value)])])) } }] } }
    fn wrap(path: &[usize],mut diff: XmlNodeDiff) -> XmlNodeDiff { for index in path.iter().rev() { diff=XmlNodeDiff::Element(XmlElementDiff { name:None,attributes:None,children:Some(XmlChildrenDiff { modified:vec![XmlChildModified { index:*index,diff }],..Default::default() }) }); } diff }
    fn patch(full: bool) -> XmlNodeDiff {
        let XmlNode::Element { attrs, .. } = successor() else { unreachable!() };
        let XmlNodeDiff::Element(edit) = cell_anchor_diff(&attrs, None) else { unreachable!() };
        let mut changes = edit.attributes.unwrap();
        changes.modified = vec![XmlAttrModified { name: "xmlns:x".into(), value: "urn:new".into() }];
        let next=if full { let XmlNode::Element { name,attrs,children }=successor() else { unreachable!() }; XmlNodeDiff::Replace { node:Some(el(&name,apply_attrs_diff(&attrs,&changes),children)) } } else { XmlNodeDiff::Element(XmlElementDiff { name:None,attributes:Some(changes),children:None }) };
        wrap(&[0,0],XmlNodeDiff::Element(XmlElementDiff { name:None,attributes:None,children:Some(XmlChildrenDiff { removed:vec![],modified:vec![XmlChildModified { index:1,diff:next }],added:vec![XmlChildAdded { index:1,item:shared() }] }) }))
    }
    fn applied(node: &XmlNode,diff: &XmlNodeDiff) -> XmlNode {
        match (node,diff) {
            (_,XmlNodeDiff::Replace { node:Some(replacement) }) => replacement.clone(),
            (XmlNode::Element { name,attrs,children },XmlNodeDiff::Element(diff)) => {
                let mut next=children.clone(); if let Some(changes)=&diff.children { for edit in &changes.modified { next[edit.index]=applied(&next[edit.index],&edit.diff); } for index in changes.removed.iter().rev() { next.remove(*index); } for edit in &changes.added { next.insert(edit.index,edit.item.clone()); } }
                el(diff.name.as_deref().unwrap_or(name),diff.attributes.as_ref().map_or_else(|| attrs.clone(),|change| { validate_xml_attrs(attrs,change).unwrap(); apply_attrs_diff(attrs,change) }),next)
            }, _ => panic!("unsupported patch"),
        }
    }
    #[test] fn narrow_header_and_full_replacement_match_materialized_addresses_and_payload() {
        let source=base(); let narrow=patch(false); let full=patch(true); let expected=applied(&source,&full); assert_eq!(applied(&source,&narrow),expected);
        let narrow_view=XmlPatchView::new(&source,&narrow).unwrap(); let full_view=XmlPatchView::new(&source,&full).unwrap(); let book=snapshot("one");
        let part="xl/worksheets/sheet1.xml";
        let direct=worksheet_address_in(&book,part,&expected,vec![0]).unwrap(); assert_eq!(worksheet_address_in_view(&book,part,&narrow_view,vec![0]).unwrap(),direct); assert_eq!(worksheet_address_in_view(&book,part,&full_view,vec![0]).unwrap(),direct);
        for path in [vec![0,0,1],vec![0,0,2],vec![0,0,2,1]] {
            let direct=cell_address_in(&book,part,&expected,path.clone()).unwrap(); let narrow_addr=cell_address_in_view(&book,part,&narrow_view,path.clone()).unwrap(); let full_addr=cell_address_in_view(&book,part,&full_view,path.clone()).unwrap();
            assert_eq!(narrow_addr,direct); assert_eq!(full_addr,direct); if path.len()==4 { assert_eq!(direct.namespace_uri,"urn:new"); }
        }
        let root=narrow_view.root(); let data=narrow_view.child(root,0).unwrap(); let row=narrow_view.child(data,0).unwrap(); let cell=narrow_view.child(row,2).unwrap();
        let (_,effective_count)=narrow_view.header(cell); assert_eq!(effective_count,Some(2));
        let (header,_)=narrow_view.header(cell); let XmlNode::Element { attrs,children,.. }=header else { unreachable!() }; assert!(children.is_empty()); assert_eq!(attrs.iter().map(|a|a.name.as_str()).collect::<Vec<_>>(),vec!["t","xmlns:x"]);
        let value=narrow_view.child(cell,0).unwrap(); let (value_header,_)=narrow_view.header(value); let XmlNode::Element { children,.. }=&source else { unreachable!() }; let XmlNode::Element { children,.. }=&children[0] else { unreachable!() }; let XmlNode::Element { children,.. }=&children[0] else { unreachable!() }; let XmlNode::Element { children,.. }=&children[1] else { unreachable!() }; assert!(std::ptr::eq(value_header,&children[0]));
        let changed=snapshot("changed"); let before=cell_address_in_view(&book,part,&narrow_view,vec![0,0,2]).unwrap(); let after=cell_address_in_view(&changed,part,&narrow_view,vec![0,0,2]).unwrap(); assert_ne!(before.revision,after.revision);
    }
}
