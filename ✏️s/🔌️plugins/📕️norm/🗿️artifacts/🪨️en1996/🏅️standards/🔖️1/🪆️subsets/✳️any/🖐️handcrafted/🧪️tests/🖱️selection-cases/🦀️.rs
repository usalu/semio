//! 🖱️ The document and the signature windows of the shared selection law, read by the editor and the viewer.

use semio_s_artifact_norm_en1996_model::En1996Snapshot;
use semio_s_plugin_norm_app_surface::selection_law::SelectionCases;

pub fn cases() -> SelectionCases<En1996Snapshot> {
    let mut document = En1996Snapshot::full_showcase();
    let mut wall = document.walls[0].clone();
    let ids = [wall.id.clone(), "second-wall".to_owned()];
    wall.id = ids[1].clone();
    document.walls.push(wall);
    let windows = [super::ROLE_ELEVATION, super::ROLE_ECCENTRICITY, super::ROLE_REDUCTION, super::ROLE_LATERAL].into_iter().map(|role| (role, "walls", ids.clone())).collect();
    SelectionCases { document, windows }
}
