//! ♿️ Detached PDF text-layer tree candidate. Not mounted.
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{tree_window_indexed_section, ActionId, Buildable, HasBase, HasChildren, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiMapBuilder, UiText, UiValue};
use semio_ui_contract::BuiltNode;

pub enum TextAction<'a> {
    Fact,
    Select(&'a str),
    Follow(&'a str),
}
pub struct TextRow<'a> {
    pub label: &'a str,
    pub action: TextAction<'a>,
    pub highlighted: bool,
}
pub struct TextAnchor {
    pub revision: [u8; 32],
    pub page: usize,
    pub layer_generation: u64,
}
/// 🔑️ The caller must own a non-reused visibility generation for this window instance.
pub fn section_key(anchor: &TextAnchor) -> String {
    let mut revision = String::with_capacity(64);
    for byte in anchor.revision { revision.push_str(&format!("{byte:02x}")); }
    format!("pdf-text-p{}-r{}-l{}", anchor.page, revision, anchor.layer_generation)
}
fn error(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "pdf text layer admission failed")
}
fn exact_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| error("pdf.text-layer.action-text"))
}
fn action(controller: &str, name: &str) -> UiAssemblyResult<ActionId> {
    ActionId::try_v1(controller, name).ok_or_else(|| error("pdf.text-layer.action"))
}
fn action_args(fields: &[(&str, &str)]) -> UiAssemblyResult<UiValue> {
    let mut args = UiMapBuilder::try_new().ok_or_else(|| error("pdf.text-layer.arguments"))?;
    for (name, value) in fields {
        args.try_insert((*name).to_owned(), UiValue::Text(exact_text(value)?))
            .map_err(|_| error("pdf.text-layer.arguments"))?;
    }
    Ok(UiValue::Map(args.finish()))
}
/// 🪟️ Build rows through the indexed-section owner, retaining each original object ID.
pub fn render_indexed_text(
    windows: &TreeWindows<'_>,
    anchor: &TextAnchor,
    controller: &str,
    object_domain: &str,
    title: &str,
    rows: &[TextRow<'_>],
    report: Option<&str>,
) -> UiAssemblyResult<BuiltNode> {
    let key = section_key(anchor);
    if !windows.try_debit_row_chrome(&key, 2 + usize::from(report.is_some())) {
        return Err(error("pdf.text-layer.chrome"));
    }
    let section = tree_window_indexed_section(windows, &key, ui::Label(UiText::clipped(title)), true, rows.len(), |ordinal| {
        let row = &rows[ordinal];
        let row_id = format!("{key}-i{ordinal}");
        let mut item = semio_ui_contract::tree_item(ui::Label(UiText::clipped(row.label)))
            .try_id(&row_id).map_err(|_| error("pdf.text-layer.row-id"))?;
        match &row.action {
            TextAction::Fact => {}
            TextAction::Select(object) => {
                let targets = serde_json::json!([{ "granularity": "object", "id": object }]).to_string();
                let args = action_args(&[("domainId", object_domain), ("targets", &targets), ("merge", "replace"), ("method", "pick")])?;
                let hover = action_args(&[("domainId", object_domain), ("channel", "pointer"), ("targets", &targets)])?;
                item = item.highlighted(row.highlighted)
                    .target(semio_plugin::activation_target((action(controller, semio_plugin::INTERACTION_SELECT_ACTION_ID)?, Some(args)))?)
                    .try_on_with(ui::Trigger::HoverPreview, action(controller, semio_plugin::INTERACTION_HOVER_ACTION_ID)?, hover)
                    .map_err(|_| error("pdf.text-layer.hover"))?;
            }
            TextAction::Follow(object) => {
                let args = action_args(&[("object", object)])?;
                item = item.target(semio_plugin::activation_target((action(controller, "go-to-target")?, Some(args)))?);
            }
        }
        item.try_build().map_err(|_| error("pdf.text-layer.row"))
    })?;
    let tree = semio_ui_contract::tree().try_id("pdf-text-tree").map_err(|_| error("pdf.text-layer.tree-id"))?
        .try_child(section).map_err(|_| error("pdf.text-layer.section"))?
        .try_build().map_err(|_| error("pdf.text-layer.tree"))?;
    let mut column = ui::column().try_id("pdf-text-layer").map_err(|_| error("pdf.text-layer.root-id"))?;
    if let Some(report) = report {
        let notice = ui::text(ui::Label(UiText::clipped(report))).live(ui::Liveness::Polite)
            .try_id("pdf-text-layer-selection").map_err(|_| error("pdf.text-layer.notice-id"))?
            .try_build().map_err(|_| error("pdf.text-layer.notice"))?;
        column = column.try_child(notice).map_err(|_| error("pdf.text-layer.notice-child"))?;
    }
    column.try_child(tree).map_err(|_| error("pdf.text-layer.tree-child"))?
        .try_build().map_err(|_| error("pdf.text-layer.root"))
}
