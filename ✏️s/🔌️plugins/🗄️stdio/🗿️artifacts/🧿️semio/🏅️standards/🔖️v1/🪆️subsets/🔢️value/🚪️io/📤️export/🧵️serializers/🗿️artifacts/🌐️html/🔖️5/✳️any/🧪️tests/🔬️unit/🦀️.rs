use super::*;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry, STDIO_SEMIOVALUE_DOCUMENT_SCHEMA};
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use semio_s_artifact_stdio_semio_value_import::deserializers::artifacts::html::v5::any::SemioValueFromHtml;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::io::text::snapshot::write_html_document;

fn cells(node: &Handle, out: &mut Vec<String>) {
    match &node.data {
        NodeData::Text { contents } => {
            if let Some(last) = out.last_mut() {
                last.push_str(&contents.borrow());
            }
        }
        NodeData::Element { name, .. } if matches!(name.local.as_ref(), "td" | "th") => out.push(String::new()),
        NodeData::Element { name, .. } if matches!(name.local.as_ref(), "head" | "caption") => return,
        _ => {}
    }
    node.children.borrow().iter().for_each(|child| cells(child, out));
}

fn row(name: &str, floors: i64, area: &str, heated: bool) -> SemioValue {
    let entry = |key: &str, value| SemioValueEntry { key: key.into(), value };
    SemioValue::Map { entries: vec![entry("name", SemioValue::Str { value: name.into() }), entry("floors", SemioValue::Int { lexeme: floors.to_string() }), entry("area", SemioValue::Float { lexeme: area.into() }), entry("heated", SemioValue::Bool { value: heated })] }
}

fn value() -> SemioValueSnapshot {
    SemioValueSnapshot { schema: STDIO_SEMIOVALUE_DOCUMENT_SCHEMA.into(), root: SemioValue::List { items: vec![row("Lobby", 1, "42.5", true), row("Büro Süd", 3, "-0.25", false)] }, nodes: Vec::new() }
}

#[semio_framework_async_macros::async_test]
async fn value_round_trips_through_html_as_text_and_html5ever_agrees() {
    let page = SemioValueToHtml::serialize(&value()).await.expect("value->html");
    let dom = html5ever::parse_document(RcDom::default(), Default::default()).one(write_html_document(&page).as_str());
    let mut seen = Vec::new();
    cells(&dom.document, &mut seen);
    assert_eq!(seen, ["name", "floors", "area", "heated", "Lobby", "1", "42.5", "true", "Büro Süd", "3", "-0.25", "false"]);
    let SemioValue::List { items } = SemioValueFromHtml::deserialize(&page).await.expect("html->value").root else { panic!("rows") };
    let SemioValue::Map { entries } = &items[1] else { panic!("row") };
    assert_eq!(entries[1].value, SemioValue::Str { value: "3".into() });
}
