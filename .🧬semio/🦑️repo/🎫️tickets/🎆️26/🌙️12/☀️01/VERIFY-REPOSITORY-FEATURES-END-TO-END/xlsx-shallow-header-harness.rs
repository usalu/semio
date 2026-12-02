#![allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)] struct XmlAttr { name: String, value: String }
#[derive(Clone, Debug, PartialEq, Eq)] enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String } }
#[derive(Clone, Debug, Default)] struct XmlElementDiff { name: Option<String>, attributes: Option<XmlAttributesDiff>, children: Option<()> }
#[derive(Clone, Debug, Default)] struct XmlAttributesDiff { removed: Vec<String>, modified: Vec<XmlAttrModified>, added: Vec<XmlAttrAdded>, order: Vec<String> }
#[derive(Clone, Debug)] struct XmlAttrModified { name: String, value: String }
#[derive(Clone, Debug)] struct XmlAttrAdded { name: String, value: String }
#[derive(Debug, PartialEq, Eq)] struct MutationApplyError { code: &'static str, message: &'static str }
impl MutationApplyError { fn new(code: &'static str, message: &'static str) -> Self { Self { code, message } } }
type MutationApplyResult<T> = Result<T, MutationApplyError>;
/* VALIDATE */
/* APPLY */
/* DRAFT */
#[cfg(test)] mod tests {
    use super::*;
    fn attr(name: &str, value: &str) -> XmlAttr { XmlAttr { name:name.into(), value:value.into() } }
    fn initial(count: usize) -> XmlNode { XmlNode::Element { name: "s:c".into(), attrs: vec![attr("xmlns:s","urn:sheet"), attr("r","C1"), attr("s:flag","x"), attr("style","7")], children: (0..count).map(|i| XmlNode::Text { text: i.to_string() }).collect() } }
    fn diff(attributes: XmlAttributesDiff) -> XmlElementDiff { XmlElementDiff { attributes: Some(attributes), ..Default::default() } }
    fn names(node: &XmlNode) -> Vec<(&str,&str)> { let XmlNode::Element { attrs, .. } = node else { unreachable!() }; attrs.iter().map(|attribute| (attribute.name.as_str(), attribute.value.as_str())).collect() }
    #[test] fn stages_prefix_and_order_without_copying_children() {
        let base=initial(50000); let XmlNode::Element { children, .. }=&base else { unreachable!() }; let first=&children[0] as *const XmlNode; let last=&children[49999] as *const XmlNode;
        let unchanged=stage_element_header(&base,&XmlElementDiff::default()).unwrap(); assert!(matches!(unchanged,StagedElementHeader::Borrowed(_))); assert!(std::ptr::eq(unchanged.header(),&base));
        let change=XmlElementDiff { name: Some("s:next".into()), attributes: Some(XmlAttributesDiff { removed: vec!["r".into()], order: vec!["xmlns:s".into(),"s:flag".into(),"style".into()], ..Default::default() }), children: None };
        let staged=stage_element_header(&base,&change).unwrap();
        let XmlNode::Element { name, children: copied, .. }=staged.header() else { unreachable!() }; assert_eq!(name,"s:next"); assert!(copied.is_empty());
        assert_eq!(names(staged.header()),vec![("xmlns:s","urn:sheet"),("s:flag","x"),("style","7")]);
        assert_eq!(&children[0] as *const XmlNode,first); assert_eq!(&children[49999] as *const XmlNode,last);
        let XmlNode::Element { attrs, .. }=&base else { unreachable!() };
        assert_eq!(names(staged.header()),apply_attrs_diff(attrs,change.attributes.as_ref().unwrap()).iter().map(|a|(a.name.as_str(),a.value.as_str())).collect::<Vec<_>>());
    }
    #[test] fn adds_removed_successor_reference_in_authored_order() {
        let base=XmlNode::Element { name:"s:c".into(), attrs:vec![attr("xmlns:s","urn:sheet"),attr("s:flag","x"),attr("style","7")], children:vec![XmlNode::Text { text:"payload".into() }] };
        let change=diff(XmlAttributesDiff { added:vec![XmlAttrAdded { name:"r".into(),value:"C1".into() }],order:vec!["xmlns:s".into(),"r".into(),"s:flag".into(),"style".into()],..Default::default() });
        let staged=stage_element_header(&base,&change).unwrap(); assert_eq!(names(staged.header()),vec![("xmlns:s","urn:sheet"),("r","C1"),("s:flag","x"),("style","7")]);
        assert!(matches!(stage_element_header(&base,&diff(XmlAttributesDiff::default())).unwrap(),StagedElementHeader::Borrowed(_)));
    }
    #[test] fn malformed_attribute_diffs_match_production_errors() {
        let base=initial(1); let XmlNode::Element { attrs, .. }=&base else { unreachable!() };
        let bad=vec![XmlAttributesDiff { removed:vec!["missing".into()],..Default::default() }, XmlAttributesDiff { removed:vec!["r".into(),"r".into()],..Default::default() }, XmlAttributesDiff { modified:vec![XmlAttrModified { name:"missing".into(),value:"x".into() }],..Default::default() }, XmlAttributesDiff { removed:vec!["r".into()],modified:vec![XmlAttrModified { name:"r".into(),value:"x".into() }],..Default::default() }, XmlAttributesDiff { added:vec![XmlAttrAdded { name:"style".into(),value:"x".into() }],..Default::default() }, XmlAttributesDiff { order:vec!["r".into()],..Default::default() }];
        for change in bad { let expected=validate_xml_attrs(attrs,&change).unwrap_err(); let actual=match stage_element_header(&base,&diff(change)) { Ok(_) => panic!("expected invalid diff"), Err(error) => error }; assert_eq!(actual,expected); }
        assert!(stage_element_header(&XmlNode::Text { text:"x".into() },&XmlElementDiff::default()).is_err());
    }
}
