//! 🖐️ EN 1993 viewer signature windows: the profile with its section classes, the buckling curves with the χ points and the bolted connection layout, read-only; each shows its diagrams with the screen-reader text and the table twin, no marker row is editable; imports nothing from the editor (`policyViewerPurityBreaches`).

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_scene::diagrams;
use semio_s_plugin_norm_app_surface::{chrome, diagram_window_definition, render_diagrams, render_text, visual_window_id, DiagramsWindowSpec};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_plugin_norm_structural_scene::{projection::memo_diagrams, Diagram2d};
use semio_ui_locale::{Locale, LocalizedLabel};

//#region 🔖️Constants
pub const BODY_PROFILE: &str = "norm.en1993.view.profile";
pub const BODY_BUCKLING: &str = "norm.en1993.view.buckling";
pub const BODY_CONNECTION: &str = "norm.en1993.view.connection";

/// 🧭️ What a signature window is about: a member or a bolted joint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Member,
    Joint,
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
    Signature { role: "profile", body_key: BODY_PROFILE, subject: Subject::Member, keys: &["profile", "class"], en: "Profile and section class", de: "Profil und Querschnittsklasse", icon: "ruler" },
    Signature { role: "buckling", body_key: BODY_BUCKLING, subject: Subject::Member, keys: &["buckling"], en: "Buckling curve", de: "Knicklinie", icon: "chart-line" },
    Signature { role: "connection", body_key: BODY_CONNECTION, subject: Subject::Joint, keys: &["bolt-layout"], en: "Bolted connection", de: "Schraubenanschluss", icon: "link" },
];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ The window kind of a signature window, stitched into the viewer manifest by `crate::create_en1993_viewer`.
pub fn definition(window: &Signature) -> WindowKindDefinition {
    WindowKindDefinition { id: visual_window_id("en1993", window.role), ..diagram_window_definition("en1993", LocalizedLabel::native(window.en, window.de), window.body_key, window.icon) }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎯️ The member and the entity (the member or a joint) a window shows for the focus: the first member and, for a joint window, the first joint of that member, else the first joint.
pub fn target<'a>(document: &'a En1993Snapshot, subject: Subject, focus: Option<&str>) -> Option<(&'a str, &'a str)> {
    let base = focus.map(|id| id.split_once(':').map_or(id, |(base, _)| base));
    let member = base.and_then(|id| document.members.iter().find(|member| member.id == id)).or_else(|| base.and_then(|id| document.joints.iter().find(|joint| joint.id == id)).and_then(|joint| document.members.iter().find(|member| member.id == joint.member_id))).or_else(|| document.members.first());
    match subject {
        Subject::Member => member.map(|member| (member.id.as_str(), member.id.as_str())),
        Subject::Joint => {
            let joint = base.and_then(|id| document.joints.iter().find(|joint| joint.id == id)).or_else(|| member.and_then(|member| document.joints.iter().find(|joint| joint.member_id == member.id))).or_else(|| document.joints.first())?;
            Some((joint.member_id.as_str(), joint.id.as_str()))
        }
    }
}

/// 📈️ The diagrams of `entity` whose key is one of `keys`, in key order, taken from the diagrams of `member`.
pub fn entity_diagrams(document: &En1993Snapshot, report: &CheckReport, member: &str, entity: &str, keys: &[&str]) -> Vec<Diagram2d> {
    let all = memo_diagrams("en1993", document, report, member, || diagrams(document, report, Some(member)));
    keys.iter().flat_map(|key| all.iter().filter(move |diagram| diagram.id.split_once(':').is_some_and(|(head, tail)| head == *key && tail == entity))).cloned().collect()
}

/// 🪟️ The read-only body of a signature window for the entity `focus` names.
pub fn render(window: &Signature, document: &En1993Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some((member, entity)) = target(document, window.subject, focus) else {
        return render_text(match window.subject {
            Subject::Member => chrome("The document has no steel member.", "Das Dokument enthält kein Stahlbauteil.", locale),
            Subject::Joint => chrome("The document has no bolted joint.", "Das Dokument enthält keinen Schraubanschluss.", locale),
        });
    };
    render_diagrams(window.body_key, &entity_diagrams(document, report, member, entity, window.keys), &DiagramsWindowSpec::default(), windows, locale)
}

/// 🪟️ The window of a body key, if the key is one of the three.
pub fn of_body(body_key: &str) -> Option<&'static Signature> {
    WINDOWS.iter().find(|window| window.body_key == body_key)
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
