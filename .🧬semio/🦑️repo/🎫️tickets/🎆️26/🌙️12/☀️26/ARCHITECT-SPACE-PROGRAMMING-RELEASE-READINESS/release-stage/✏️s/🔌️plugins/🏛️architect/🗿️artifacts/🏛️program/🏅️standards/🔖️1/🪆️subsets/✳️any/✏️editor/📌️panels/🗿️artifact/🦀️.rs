//! 📄️ Architect document panel — the artifact's entity tree: the register roster and the element list.
//!
//! 🪟️ The register roster and the element list are **virtualised**, not chunked. One `registers`
//! section spans the whole roster and one `elements` section spans the whole document; each reports its
//! full `total` and materialises only the row window the host asked for (`TreeWindows::for_body`,
//! threaded in from `ArchitectPlayApp::render`). The `.chunks(UI_FIXED_LIST_ITEMS)`-into-
//! "Registers 1–32"/"33–64"/"65–66"-sections idiom this panel used to carry is gone with it, and so is
//! the hard `ui.fixed-capacity` fault a program with more than 32 elements used to hit.

use crate::editor::architect::catalog::register_name;
use crate::editor::architect::editor_vocabulary::ui_label;
use crate::editor::architect::editor_vocabulary::ARCHITECT_INTERACTION_PROGRAM;
use crate::editor::architect::editor_vocabulary::{ui_node, ui_text, ui_value_map, ui_value_text, ARCHITECT_APP_ID, ARCHITECT_INTERACTION_GRANULARITY_ENTITY};
use crate::standards::v1::subsets::any::schema::inferences::status_summary;
use crate::standards::v1::subsets::any::schema::registers::{ProgramElement, ProgramElementKind};
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_plugin::row_target;
use semio_plugin::surface_name;
use semio_plugin::tree_item_desc;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;

//#region 🔖️Constants
pub const ARCHITECT_BODY_ARTIFACT: &str = "architect.document";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🏛️ Stitched into the app manifest by `crate::editor::architect::create_architect_app`.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(ARCHITECT_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🏷️ A program element kind in the view's language.
fn element_kind_name(kind: &ProgramElementKind, locale: semio_plugin::Locale) -> &'static str {
    let (en, de) = match kind {
        ProgramElementKind::Building => ("Building", "Gebäude"),
        ProgramElementKind::Campus => ("Campus", "Campus"),
        ProgramElementKind::Floor => ("Floor", "Geschoss"),
        ProgramElementKind::Zone => ("Zone", "Zone"),
        ProgramElementKind::Room => ("Room", "Raum"),
        ProgramElementKind::Suite => ("Suite", "Raumgruppe"),
        ProgramElementKind::Department => ("Department", "Abteilung"),
        ProgramElementKind::System => ("System", "System"),
        ProgramElementKind::Circulation => ("Circulation", "Erschliessung"),
        ProgramElementKind::Support => ("Support", "Nebenfläche"),
        ProgramElementKind::Outdoor => ("Outdoor", "Aussenraum"),
        ProgramElementKind::FurnitureGroup => ("Furniture group", "Möbelgruppe"),
        ProgramElementKind::Other => ("Other", "Sonstiges"),
    };
    surface_name(locale, en, de)
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: element rows are the "program"
/// interaction domain's sole real pick surface — keyed by the RAW `EntityId` (already globally unique,
/// unlike note's nested block ids, so no row-id prefix/mapping is needed) and carrying nothing but
/// their granularity. The activation a click needs is the ONE tree-level `interactionSelect` binding
/// `PanelTreeBuilder::interaction_domain` stamps, so a pick row costs zero `UiValue` arena — which is
/// what lets a whole window of them exist. Register rows are entity groups whose row target only navigates (`selectRegister` switches the active register,
/// it never mutates the artifact) and sit in the SAME tree.
fn element_row(element: &ProgramElement, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let id = element.header.id.to_string();
    let row = semio_ui_contract::tree_item(ui_label(format!("{} ({})", element.header.name, element_kind_name(&element.kind, locale)))?).description(ui_text(&id)?).granularity(ui_text(ARCHITECT_INTERACTION_GRANULARITY_ENTITY)?);
    ui_node(row, &id)
}

/// 🪟️ The 66-row register summary is authored CLOSED: the first-paint row budget is shared across the
/// body in document order, so an open register roster would swallow all of it and the elements section
/// — this panel's actual subject and its only pick surface — would materialise zero rows on a cold
/// paint. Closed, it still stamps its full `total`, so the host can open and stream it on demand.
pub fn render(program: &ProgramSnapshot, windows: &TreeWindows<'_>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let summary = status_summary(program);
    PanelTreeBuilder::new("architect-document")?
        .window_section(windows, "architect-document.registers", Some(ui_label(surface_name(locale, "Registers", "Register"))?), false, &summary.by_register, |row| {
            let id = format!("architect-document.register.{}", row.register);
            let target = row_target(ARCHITECT_APP_ID, Some(ui_value_map([("registerId", ui_value_text(&row.register)?)])?), Some("selectRegister"))?;
            let mut node = tree_item_desc(id, ui_label(format!("{} ({})", register_name(&row.register, locale), row.count))?, None)?;
            if let semio_plugin::Component::TreeItem(props) = &mut node.component {
                props.target = Some(target);
            }
            Ok(node)
        })?
        .window_section_or_placeholder(windows, "architect-document.elements", Some(ui_label(surface_name(locale, "Elements", "Elemente"))?), true, &program.elements, |element| element_row(element, locale), ui_label(surface_name(locale, "(none)", "(keine)"))?)?
        .interaction_domain(ARCHITECT_APP_ID, ARCHITECT_INTERACTION_PROGRAM)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
