//! 🖐️ EN 1994 viewer signature windows: the composite section, the stud layout with the degree of shear connection and the composite slab, read-only; each shows its diagrams with the screen-reader text and the table twin, no marker row is editable; imports nothing from the editor (`policyViewerPurityBreaches`).

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_artifact_norm_en1994_scene::diagrams;
use semio_s_plugin_norm_app_surface::{chrome, diagram_window_definition, render_diagrams, render_text, visual_window_id, DiagramsWindowSpec};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_plugin_norm_structural_scene::{projection::memo_diagrams, Diagram2d};
use semio_ui_locale::{Locale, LocalizedLabel};

//#region 🔖️Constants
pub const BODY_COMPOSITE: &str = "norm.en1994.view.composite";
pub const BODY_STUDS: &str = "norm.en1994.view.studs";
pub const BODY_SLAB: &str = "norm.en1994.view.slab";

/// 🧭️ What a signature window is about: a composite beam or a composite slab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Beam,
    Slab,
}

/// 🪟️ One signature window: role, body key, subject, diagram keys, names and icon.
pub struct Signature {
    pub role: &'static str,
    pub body_key: &'static str,
    pub subject: Subject,
    pub keys: &'static [&'static str],
    pub en: &'static str,
    pub de: &'static str,
    pub icon: &'static str,
}

/// 🪟️ The three signature windows in workspace order.
pub const WINDOWS: [Signature; 3] = [
    Signature { role: "composite", body_key: BODY_COMPOSITE, subject: Subject::Beam, keys: &["composite-section", "stress-blocks"], en: "Composite section", de: "Verbundquerschnitt", icon: "layers" },
    Signature { role: "studs", body_key: BODY_STUDS, subject: Subject::Beam, keys: &["stud-layout", "partial-connection"], en: "Stud layout", de: "Dübelanordnung", icon: "link" },
    Signature { role: "slab", body_key: BODY_SLAB, subject: Subject::Slab, keys: &["slab-span"], en: "Composite slab", de: "Verbunddecke", icon: "layers" },
];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ The window kind of a signature window, stitched into the viewer manifest by `crate::create_en1994_viewer`.
pub fn definition(window: &Signature) -> WindowKindDefinition {
    WindowKindDefinition { id: visual_window_id("en1994", window.role), ..diagram_window_definition("en1994", LocalizedLabel::native(window.en, window.de), window.body_key, window.icon) }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎯️ The id of the beam or slab a window shows for the focus: the one the focus names (a derived id such as `beam-B1:stud-3` belongs to `beam-B1`), else the first.
pub fn target<'a>(document: &'a En1994Snapshot, subject: Subject, focus: Option<&str>) -> Option<&'a str> {
    let base = focus.map(|id| id.split_once(':').map_or(id, |(base, _)| base));
    match subject {
        Subject::Beam => base.and_then(|id| document.beams.iter().find(|beam| beam.id == id)).or_else(|| document.beams.first()).map(|beam| beam.id.as_str()),
        Subject::Slab => base.and_then(|id| document.slabs.iter().find(|slab| slab.id == id)).or_else(|| document.slabs.first()).map(|slab| slab.id.as_str()),
    }
}

/// 📈️ The diagrams of `entity` whose key is one of `keys`, in key order.
pub fn entity_diagrams(document: &En1994Snapshot, report: &CheckReport, entity: &str, keys: &[&str]) -> Vec<Diagram2d> {
    let all = memo_diagrams("en1994", document, report, entity, || diagrams(document, report, Some(entity)));
    keys.iter().flat_map(|key| all.iter().filter(move |diagram| diagram.id.split_once(':').is_some_and(|(head, tail)| head == *key && tail == entity))).cloned().collect()
}

/// 🪟️ The read-only body of a signature window for the entity `focus` names.
pub fn render(window: &Signature, document: &En1994Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(entity) = target(document, window.subject, focus) else {
        return render_text(match window.subject {
            Subject::Beam => chrome("The document has no composite beam.", "Das Dokument enthält keinen Verbundträger.", locale),
            Subject::Slab => chrome("The document has no composite slab.", "Das Dokument enthält keine Verbunddecke.", locale),
        });
    };
    render_diagrams(window.body_key, &entity_diagrams(document, report, entity, window.keys), &DiagramsWindowSpec::default(), windows, locale)
}

/// 🪟️ The window of a body key, if the key is one of the three.
pub fn of_body(body_key: &str) -> Option<&'static Signature> {
    WINDOWS.iter().find(|window| window.body_key == body_key)
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
