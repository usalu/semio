use crate::schema::snapshot::retained::{RetainedXmlAttribute, RetainedXmlDocument, RetainedXmlNode, RetainedXmlNodeKind};
use crate::schema::snapshot::{XmlNode, retained::text};
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };

fn turn(caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant, step: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome) -> RetainedCloneStep {
    let mut outcome = None;
    caller.turn(STOCK, |cx| {
        let (actual, work) = cx.with_original_effect(grant, |_, effect| step(effect))?.expect("original effect");
        assert_eq!(u128::from(work), actual.work);
        cx.consume_work(work);
        let step = actual.result.unwrap();
        cx.consume_retained(step.progress())?;
        outcome = Some(step);
        Ok(())
    }).unwrap();
    outcome.unwrap()
}

fn element(name: &str, first_attribute: usize, attribute_count: usize, first_child: Option<usize>) -> RetainedXmlNode {
    RetainedXmlNode {
        next_sibling: None,
        value: RetainedXmlNodeKind::Element { name: text(name).unwrap(), first_attribute, attribute_count, first_child },
    }
}

#[test]
fn original_xml_rows_build_the_shared_indexed_document() {
    let fixture = include_str!("📄️drawing.xml").trim();
    let mut oracle = quick_xml::Reader::from_str(fixture);
    let mut names = Vec::new();
    loop {
        match oracle.read_event().unwrap() {
            quick_xml::events::Event::Start(element) | quick_xml::events::Event::Empty(element) => names.push(element.name().as_ref().to_vec()),
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    assert_eq!(names, [b"svg".to_vec(), b"g".to_vec(), b"path".to_vec(), b"path".to_vec()]);
    let expected = xml_document_from_text(fixture).unwrap();
    let Some(XmlNode::Element { children, .. }) = &expected.root else { panic!("root element") };
    let XmlNode::Element { children: paths, .. } = &children[0] else { panic!("group element") };
    let mut doc = RetainedXmlDocument::default();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d52), Generation(1), STOCK, || Some(1_000), 1_500, 1_000_000);
    for (index, path) in paths.iter().enumerate() {
        let XmlNode::Element { attrs, .. } = path else { panic!("path element") };
        let mut attr = Some(RetainedXmlAttribute { name: text(&attrs[0].name).unwrap(), value: text(&attrs[0].value).unwrap() });
        if index == 0 {
            let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..STOCK };
            let step = turn(&mut caller, denied, |effect| doc.append_attribute_original(&mut attr, effect));
            assert_eq!(step.progress(), Default::default());
            assert!(attr.is_some());
        }
        for _ in 0..8 {
            if attr.is_none() { break; }
            turn(&mut caller, STOCK, |effect| doc.append_attribute_original(&mut attr, effect));
        }
        assert!(attr.is_none());
        let mut node = Some(element("path", index, 1, None));
        for _ in 0..8 {
            if node.is_none() { break; }
            turn(&mut caller, STOCK, |effect| doc.append_node_original(&mut node, effect));
        }
        assert!(node.is_none());
    }
    assert!(doc.next_link_demand(1, 0).is_err());
    turn(&mut caller, STOCK, |effect| doc.link_siblings_original(0, 1, effect));
    for (name, child) in [("g", 0), ("svg", 2)] {
        let mut node = Some(element(name, 0, 0, Some(child)));
        for _ in 0..8 {
            if node.is_none() { break; }
            turn(&mut caller, STOCK, |effect| doc.append_node_original(&mut node, effect));
        }
        assert!(node.is_none());
    }
    let root_bytes = std::mem::size_of::<Option<usize>>();
    let denied = RetainedCloneGrant { maximum_copy_bytes: root_bytes - 1, ..STOCK };
    assert_eq!(turn(&mut caller, denied, |effect| doc.select_root_original(3, effect)).progress(), Default::default());
    assert_eq!(doc.root, None);
    let selected = turn(&mut caller, STOCK, |effect| doc.select_root_original(3, effect));
    assert_eq!(selected.progress(), semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: root_bytes, ..Default::default() });
    assert_eq!(doc.root, Some(3));
    assert_eq!(turn(&mut caller, STOCK, |effect| doc.select_root_original(3, effect)).progress(), Default::default());
    doc.validate().unwrap();
    assert_eq!(doc.materialize_exact().unwrap(), expected);
    caller.retire(STOCK);
    let birth = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: owned_retirement_birth_bytes::<RetainedXmlDocument>(), maximum_release_bytes: 0, maximum_depth: 2 };
    let (mut owner, _) = admit_owned_retirement(doc, birth).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.next_demand(STOCK.maximum_copy_bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        if matches!(owner.close_step(grant).unwrap(), RetainedCloneStep::Complete(_)) { break; }
    }
    assert!(owner.terminal_is_empty());
}
