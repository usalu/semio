//! 📊️ Trinity Jack app — Results window (jack-query table/graph render).

use crate::standards::v1::subsets::any::schema::ast::{QueryResult, QueryResultKind};
use semio_framework_graph_manifest::PropertyValue;
use semio_plugin::{scene_surface, BuiltNode, NodeGraphScene, TableScene, UiAssemblyResult};
use semio_ui_contract::SurfaceKind;

fn property_value_to_string(value: &PropertyValue) -> String {
    match value {
        PropertyValue::String(text) | PropertyValue::Integer(text) => text.clone(),
        PropertyValue::Bytes(bytes) => format!("{bytes:02x?}"),
        PropertyValue::Ref(id) => format!("ref({id:?})"),
        PropertyValue::Number(number) => number.to_string(),
        PropertyValue::Bool(flag) => flag.to_string(),
        PropertyValue::Null => "null".into(),
        PropertyValue::Array(items) => semio_framework_pack_json::to_json_string(items),
        PropertyValue::Object(map) => semio_framework_pack_json::to_json_string(map),
    }
}

fn result_to_table(parsed: &QueryResult) -> (String, String) {
    let columns: Vec<semio_framework_pack_json::Value> = parsed.columns.iter().map(|column| semio_framework_pack_json::json!({ "id": column, "label": column })).collect();
    let rows: Vec<semio_framework_pack_json::Value> = parsed
        .rows
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let mut record = semio_framework_pack_json::Object::new();
            record.insert("index", semio_framework_pack_json::json!(index + 1));
            for (column, value) in parsed.columns.iter().zip(row.iter()) {
                record.insert(column.clone(), semio_framework_pack_json::json!(property_value_to_string(value)));
            }
            semio_framework_pack_json::Value::Object(record)
        })
        .collect();
    (semio_framework_pack_json::to_json_string(&columns), semio_framework_pack_json::to_json_string(&rows))
}

pub fn render(surface_id: &str, _controller_id: &str, result: Option<&QueryResult>, error: Option<&str>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    if let Some(error) = error {
        return semio_plugin::built_text_node(semio_ui_locale::Label::data(error)).map_err(|_| semio_plugin::PluginAssemblyError::new("trinity.query.error-label", "the query error exceeds its UI label bound"));
    }
    let empty = QueryResult::table(Vec::new(), Vec::new());
    let result = result.unwrap_or(&empty);
    if result.kind == QueryResultKind::Graph {
        if let Some(fixture) = &result.graph_snapshot {
            let (nodes, edges, viewport) = crate::editor::jack::content_to_workflow(&fixture.camera,fixture.as_ref());
            return scene_surface(surface_id, SurfaceKind::NodeGraph, &NodeGraphScene::base(nodes, edges, viewport), semio_plugin::surface_name(locale, "Result graph", "Ergebnisgraph"), None);
        }
    }
    let (columns_json, rows_json) = result_to_table(result);
    scene_surface(surface_id, SurfaceKind::Table, &TableScene::base(columns_json, rows_json), semio_plugin::surface_name(locale, "Result table", "Ergebnistabelle"), None)
}
