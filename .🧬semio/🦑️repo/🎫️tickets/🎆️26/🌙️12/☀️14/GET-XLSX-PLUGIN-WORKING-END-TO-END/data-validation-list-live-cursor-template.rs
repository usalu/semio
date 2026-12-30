//! 🧪 Compile the exact live XML validation cursor against minimal XML data ports.
extern crate self as semio_s_artifact_stdio_xml;

pub mod schema {
    pub mod snapshot {
        #[derive(Clone)]
        pub struct XmlAttr { pub name: String, pub value: String }
    }
}

use schema::snapshot::XmlAttr;

#[derive(Clone)]
pub enum XmlNode {
    Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
    Text { text: String },
    CData { text: String },
    Comment { text: String },
    ProcessingInstruction { target: String, data: String },
}

#[path = __VALIDATION__]
mod validation;
pub use validation::{classify_literal_validation, LiteralValidationRule, ValidationDraft, ValidationOutcome};
#[path = __AGGREGATION__]
mod aggregation;
pub use aggregation::{ValidationAggregationCursor, ValidationScanInput, ValidationScanSource, ValidationScanStep};
#[path = __XML_CURSOR__]
mod xml_cursor;
pub use xml_cursor::ValidationWorksheetCursor;

fn node(name: &str, attrs: Vec<(&str, &str)>, children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.into_iter().map(|(name, value)| XmlAttr { name: name.into(), value: value.into() }).collect(), children }
}

fn label(outcome: ValidationOutcome) -> &'static str {
    match outcome {
        ValidationOutcome::NotApplicable => "not-applicable",
        ValidationOutcome::Accept => "accept",
        ValidationOutcome::Reject => "reject",
        ValidationOutcome::Warning => "warning",
        ValidationOutcome::NoAlert => "no-alert",
        ValidationOutcome::Indeterminate => "indeterminate",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let count: usize = args[3].parse().expect("count");
    assert_eq!(args.len(), 4 + count * 8);
    let mut rules = Vec::new();
    for item in args[4..].chunks_exact(8) {
        let mut attrs = vec![("type",item[5].as_str()),("sqref",item[0].as_str()),("allowBlank",if item[4] == "true" {"1"} else {"0"}),("errorStyle",item[3].as_str())];
        match item[2].as_str() { "true" => attrs.push(("showErrorMessage","1")), "false" => attrs.push(("showErrorMessage","0")), "null" => {}, _ => panic!("show") }
        let mut children = vec![node("formula1",vec![],vec![XmlNode::Text{text:item[1].clone()}])];
        if item[7] != "null" { children.push(node("formula2",vec![],vec![XmlNode::Text{text:item[7].clone()}])); }
        if item[6] != "true" { children.push(node("unknown",vec![],vec![])); }
        rules.push(node("dataValidation",attrs,children));
    }
    let root = node("worksheet",vec![("xmlns","http://schemas.openxmlformats.org/spreadsheetml/2006/main")],vec![node("dataValidations",vec![],rules)]);
    let source = ValidationScanSource { snapshot: 7, generation: 1, revision: [2;32] };
    let draft = match args[1].as_str() { "blank" => ValidationDraft::Blank, "number" => ValidationDraft::Number(args[2].parse().unwrap()), _ => ValidationDraft::Unsupported };
    let mut cursor = ValidationWorksheetCursor::new(&root,&args[0],draft,source).unwrap();
    assert_eq!(cursor.advance(&root,source,false),ValidationScanStep::Pending);
    let mut turns = 0usize;
    let outcome = loop {
        turns += 1;
        assert!(turns <= count + 5);
        match cursor.advance(&root,source,true) {
            ValidationScanStep::Progress => {},
            ValidationScanStep::Complete(outcome) => break outcome,
            other => panic!("unexpected step: {other:?}"),
        }
    };
    let changed = ValidationScanSource { generation: source.generation + 1, ..source };
    assert_eq!(cursor.advance(&root,changed,false),ValidationScanStep::Pending);
    assert_eq!(cursor.advance(&root,changed,true),ValidationScanStep::Stale);
    let mut foreign = ValidationWorksheetCursor::new(&root,&args[0],draft,source).unwrap();
    let other = root.clone();
    assert_eq!(foreign.advance(&other,source,true),ValidationScanStep::Stale);
    let mut cancel = ValidationWorksheetCursor::new(&root,&args[0],draft,source).unwrap();
    assert_eq!(cancel.advance(&root,source,true),ValidationScanStep::Progress);
    assert_eq!(cancel.cancel(source,true),ValidationScanStep::Cancelled);
    assert_eq!(cancel.advance(&root,source,true),ValidationScanStep::Cancelled);
    println!("{}|{}",label(outcome),turns);
}
