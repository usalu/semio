//! 🖐️ EN 1992 viewer signature windows: the RC section, the strain and stress block, the M–N interaction and the crack width of the member in focus, read-only; each shows its diagrams with the screen-reader text and the table twin, no marker row is editable; imports nothing from the editor (`policyViewerPurityBreaches`).

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1992_model::{En1992Snapshot, RcMember};
use semio_s_artifact_norm_en1992_scene::diagrams;
use semio_s_plugin_norm_app_surface::{chrome, diagram_window_definition, render_diagrams, render_text, visual_window_id, DiagramsWindowSpec};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_plugin_norm_structural_scene::{projection::memo_diagrams, Diagram2d};
use semio_ui_locale::{Locale, LocalizedLabel};

//#region 🔖️Constants
pub const BODY_SECTION: &str = "norm.en1992.view.section";
pub const BODY_STRAIN: &str = "norm.en1992.view.strain";
pub const BODY_INTERACTION: &str = "norm.en1992.view.interaction";
pub const BODY_CRACK: &str = "norm.en1992.view.crack";

/// 🪟️ One signature window: role, body key, diagram keys, names and icon.
pub struct Signature {
    pub role: &'static str,
    pub body_key: &'static str,
    pub keys: &'static [&'static str],
    pub en: &'static str,
    pub de: &'static str,
    pub icon: &'static str,
}

/// 🪟️ The four signature windows in workspace order.
pub const WINDOWS: [Signature; 4] = [
    Signature { role: "section", body_key: BODY_SECTION, keys: &["rc-section"], en: "RC section designer", de: "Stahlbeton-Querschnittseditor", icon: "layers" },
    Signature { role: "strain", body_key: BODY_STRAIN, keys: &["stress-block"], en: "Strain and stress block", de: "Dehnungs- und Spannungsblock", icon: "activity" },
    Signature { role: "interaction", body_key: BODY_INTERACTION, keys: &["interaction-my-n"], en: "M–N interaction", de: "M–N-Interaktion", icon: "target" },
    Signature { role: "crack", body_key: BODY_CRACK, keys: &["crack-width-moment", "crack-pattern"], en: "Crack width", de: "Rissbreite", icon: "ruler" },
];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ The window kind of a signature window, stitched into the viewer manifest by `crate::create_en1992_viewer`.
pub fn definition(window: &Signature) -> WindowKindDefinition {
    WindowKindDefinition { id: visual_window_id("en1992", window.role), ..diagram_window_definition("en1992", LocalizedLabel::native(window.en, window.de), window.body_key, window.icon) }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎯️ The member the focus names (a derived entity id such as `beam:bar-0` belongs to `beam`), else the first member.
pub fn member_of<'a>(document: &'a En1992Snapshot, focus: Option<&str>) -> Option<&'a RcMember> {
    let base = focus.map(|id| id.split_once(':').map_or(id, |(base, _)| base));
    base.and_then(|id| document.members.iter().find(|member| member.id == id)).or_else(|| document.members.first())
}

/// 📈️ The diagrams of `member` whose key is one of `keys`, in key order.
pub fn member_diagrams(document: &En1992Snapshot, report: &CheckReport, member: &str, keys: &[&str]) -> Vec<Diagram2d> {
    let all = memo_diagrams("en1992", document, report, member, || diagrams(document, report, Some(member)));
    keys.iter().flat_map(|key| all.iter().filter(move |diagram| diagram.id.split(':').next() == Some(*key))).cloned().collect()
}

/// 🪟️ The read-only body of a signature window for the member `focus` names.
pub fn render(window: &Signature, document: &En1992Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = member_of(document, focus) else { return render_text(chrome("The document has no reinforced concrete member.", "Das Dokument enthält kein Stahlbetonbauteil.", locale)) };
    render_diagrams(window.body_key, &member_diagrams(document, report, &member.id, window.keys), &DiagramsWindowSpec::default(), windows, locale)
}

/// 🪟️ The window of a body key, if the key is one of the four.
pub fn of_body(body_key: &str) -> Option<&'static Signature> {
    WINDOWS.iter().find(|window| window.body_key == body_key)
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
