//! 📄️ Sourcing curation app panel — the artifact tree: every stock kind, with how many of it are curated.

use crate::editor::sourcing::editor_vocabulary::{SOURCING_OBJECT_GRANULARITY, SOURCING_ROWS_DOMAIN};
use crate::editor::sourcing::terminology::SourcingLabels;
use crate::schema::{catalog_kind_name, catalog_typology_path};
use crate::{stock_of, CurationSnapshot};
use semio_plugin::{Buildable, HasBase};
use semio_plugin::BuiltNode;
use semio_plugin::Locale;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;
use semio_ui_locale::LocalizedLabel;
use std::collections::HashMap;

//#region 🔖️Constants
pub const SOURCING_CURATION_BODY_ARTIFACT: &str = "sourcing.artifact";
pub const SOURCING_CURATION_ARTIFACT_STOCK: &str = "sourcing-curation-artifact.stock";
/// 🎯️ The editor surface id (`surface_app_id` of `SOURCING_DIALECT` in the editor role) the artifact tree's `interactionSelect` binding addresses.
pub const SOURCING_CURATION_EDITOR_APP_ID: &str = "s.sourcing.curation@1/*#editor";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(SOURCING_CURATION_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🏷️ Admits one tree text — a description, an icon key or an interaction granularity id.
fn admitted_text(value: impl AsRef<str>) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value.as_ref()).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "sourcing artifact tree text admission failed"))
}

/// 🪟️ The artifact tree: one windowed section of the stock kinds. Each row's id is the RAW kind id `rows_topology`
/// registers in the `rows` domain, and `granularity` makes it a pick target of the tree's one `interactionSelect`
/// binding, so no row binds anything itself. The section stamps its real `total` and materialises only the host's slice;
/// an empty stock shows one placeholder row.
pub fn render(document: &CurationSnapshot, labels: &SourcingLabels, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let stock = stock_of(document);
    let curated: HashMap<&str, u32> = document.curated.iter().map(|item| (item.object_id.as_str(), item.count)).collect();
    fn refused<E>(_: E) -> PluginAssemblyError { PluginAssemblyError::new("ui.fixed-capacity", "sourcing artifact tree row admission failed") }
    let label = |text: &str| semio_ui_contract::Label::try_from(text).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "sourcing artifact tree label admission failed"));
    PanelTreeBuilder::new("sourcing-curation-artifact")?
        .window_section_or_placeholder(
            windows,
            SOURCING_CURATION_ARTIFACT_STOCK,
            Some(label(labels.stock.as_str())?),
            true,
            &stock,
            |kind| {
                let description = format!("{} · {}/{}", catalog_typology_path(kind, locale), curated.get(kind.id.as_str()).copied().unwrap_or(0), kind.availability);
                ui::tree_item(label(&catalog_kind_name(kind, locale))?)
                    .try_id(kind.id.as_str())
                    .map_err(refused)?
                    .icon(admitted_text("box")?)
                    .description(admitted_text(description)?)
                    .granularity(admitted_text(SOURCING_OBJECT_GRANULARITY)?)
                    .try_build()
                    .map_err(refused)
            },
            labels.no_stock.as_str(),
        )?
        .interaction_domain(SOURCING_CURATION_EDITOR_APP_ID, SOURCING_ROWS_DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
