//! 🧾️ The table surface and the report rows both apps show.

use semio_framework_pack_json::Value;
use semio_plugin::{scene_surface, BuiltNode, TableScene, UiAssemblyResult};
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::Nest2dSnapshot;
use semio_ui_locale::Locale;

/// 🫳️ The drag type the layout canvas accepts.
pub const CATALOGUE_DRAG_MIME: &str = "application/x-semio-catalogue-item";
/// 🔤️ The report's column headers.
pub const REPORT_COLUMNS: [(&str, &str, &str); 2] = [("figure", "Figure", "Kennzahl"), ("value", "Value", "Wert")];

/// 🔤️ A table cell or header text.
pub fn text(value: impl Into<String>) -> Value {
    Value::String(value.into())
}

/// 🧱️ One table surface: columns are `(id, English, German)`, a row is its id and one text per column. A picked row selects in `selection` `(domain, granularity)` when given.
pub fn table(window: &str, locale: Locale, name: (&'static str, &'static str), columns: &[(&str, &'static str, &'static str)], rows: Vec<(String, Vec<String>)>, selection: Option<(&str, &str)>) -> UiAssemblyResult<BuiltNode> {
    surface(window, locale, name, columns, rows, selection, None)
}

type Payload<'a> = Option<&'a dyn Fn(&str) -> Option<Value>>;

fn surface(window: &str, locale: Locale, name: (&'static str, &'static str), columns: &[(&str, &'static str, &'static str)], rows: Vec<(String, Vec<String>)>, selection: Option<(&str, &str)>, payload: Payload<'_>) -> UiAssemblyResult<BuiltNode> {
    let columns_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(columns.iter().map(|(id, en, de)| semio_framework_pack_json::object([("id".into(), text(*id)), ("label".into(), text(semio_plugin::surface_name(locale, en, de)))])).collect::<Vec<_>>()));
    let rows_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(rows.into_iter().map(|(id, cells)| {
        let dragged = payload.and_then(|payload| payload(&id));
        let mut members = vec![("id".to_string(), text(id))];
        members.extend(columns.iter().zip(cells).map(|((column, _, _), cell)| ((*column).to_string(), text(cell))));
        members.extend(dragged.map(|drag| ("_drag".to_string(), drag)));
        semio_framework_pack_json::object(members)
    }).collect::<Vec<_>>()));
    let mut scene = TableScene::base(columns_json, rows_json);
    if payload.is_some() {
        scene.row_drag_mime = Some(CATALOGUE_DRAG_MIME.into());
    }
    if let Some((domain, granularity)) = selection {
        scene.domain_id = Some(domain.into());
        scene.domain_granularity_id = Some(granularity.into());
    }
    scene_surface(window, semio_ui_contract::SurfaceKind::Table, &scene, semio_plugin::surface_name(locale, name.0, name.1), None)
}

/// 🫳️ The table of [`table`] whose rows with a payload can be dragged onto the layout; the canvas takes drags of this type.
pub fn draggable_table(window: &str, locale: Locale, name: (&'static str, &'static str), columns: &[(&str, &'static str, &'static str)], rows: Vec<(String, Vec<String>)>, selection: Option<(&str, &str)>, payload: impl Fn(&str) -> Option<Value>) -> UiAssemblyResult<BuiltNode> {
    surface(window, locale, name, columns, rows, selection, Some(&payload))
}

/// 📇️ The figures first, then one row per broken rule.
pub fn report_rows(document: &Nest2dSnapshot, locale: Locale) -> Vec<(String, Vec<String>)> {
    let figures = super::figures(document);
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de).to_string();
    let mut rows: Vec<(String, Vec<String>)> = [
        ("placed", say("Placed copies", "Platzierte Stücke"), figures.placed.to_string()),
        ("unplaced", say("Unplaced copies", "Nicht platzierte Stücke"), figures.unplaced.to_string()),
        ("used-stock", say("Used sheets", "Belegte Tafeln"), figures.used_stock.to_string()),
        ("utilisation", say("Utilisation", "Auslastung"), format!("{:.1} %", figures.utilisation * 100.0)),
        ("used-length", say("Used length", "Genutzte Länge"), format!("{:.1} mm", figures.used_length)),
        ("cut-length", say("Cut length", "Schnittlänge"), format!("{:.1} mm", figures.cut_length)),
        ("pierces", say("Pierces", "Einstiche"), figures.pierces.to_string()),
        ("remnants", say("Reusable remnants", "Nutzbare Reste"), figures.remnants.to_string()),
    ].into_iter().map(|(id, name, value)| (id.to_string(), vec![name, value])).collect();
    for (index, violation) in super::violations(document).iter().enumerate() {
        let keys = violation.keys.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
        rows.push((format!("violation:{index}"), vec![format!("! {}", super::words::violation(violation.kind, locale)), keys]));
    }
    rows
}

