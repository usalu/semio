//! 🖱️ The document and the signature windows of the shared selection law, read by the editor and the viewer.

use semio_s_artifact_norm_en1999_model::En1999Snapshot;
use semio_s_plugin_norm_app_surface::selection_law::SelectionCases;

pub fn cases() -> SelectionCases<En1999Snapshot> {
    let document = En1999Snapshot::full_showcase();
    let members = || [document.members.first(), document.members.last()].map(|member| member.expect("a member").id.clone());
    let windows = [super::ROLE_ALLOY, super::ROLE_HAZ, super::ROLE_BUCKLING].into_iter().map(|role| (role, "members", members())).collect();
    SelectionCases { document, windows }
}
