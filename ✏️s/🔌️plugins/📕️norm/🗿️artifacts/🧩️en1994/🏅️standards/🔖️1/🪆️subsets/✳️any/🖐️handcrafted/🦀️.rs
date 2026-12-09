//! 🖐️ EN 1994 handcrafted workspace: the modes Beams, Shear connection and Slabs, their window trees per device class and the three signature windows (composite section, stud layout, composite slab). One source for the app and the read-only app: the viewer drops the outliner and properties windows it does not declare.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; building blocks: `semio_s_plugin_norm_app_surface::{Workspace, WorkspaceMode, blocks}`.

use semio_s_plugin_norm_app_surface::blocks::{joined, one, tabs};
use semio_s_plugin_norm_app_surface::{pane_tabs_active, Workspace, WorkspaceMode};

//#region 🔖️Ids
pub const VARIANT: &str = "en1994";
pub const MODE_BEAMS: &str = "beams";
pub const MODE_SHEAR_CONNECTION: &str = "shear-connection";
pub const MODE_SLABS: &str = "slabs";
pub const ROLE_OUTLINER: &str = "outliner";
pub const ROLE_PROPERTIES: &str = "properties";
pub const ROLE_VIEWPORT: &str = "viewport";
pub const ROLE_DIAGRAMS: &str = "diagrams";
pub const ROLE_CHECKS: &str = "checks";
pub const ROLE_COMPOSITE: &str = "composite";
pub const ROLE_STUDS: &str = "studs";
pub const ROLE_SLAB: &str = "slab";

/// 🪟️ The windows that draw and edit the domain object of EN 1994 (the composite section with its plastic neutral axis, the stud layout with the degree of shear connection and the composite slab), in workspace order.
pub const SIGNATURE: [&str; 3] = [ROLE_COMPOSITE, ROLE_STUDS, ROLE_SLAB];
//#endregion 🔖️Ids

/// 🎭️ Beams: the composite section in the centre, the outliner and the properties on the left, the 3D model and the diagrams over the checks on the right.
fn beams(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_BEAMS,
        "Beams",
        "Träger",
        "building",
        &SIGNATURE,
        ROLE_COMPOSITE,
        &[ROLE_COMPOSITE, ROLE_OUTLINER, ROLE_PROPERTIES, ROLE_CHECKS, ROLE_DIAGRAMS, ROLE_VIEWPORT, ROLE_STUDS, ROLE_SLAB],
        joined(true, vec![
            (0.22, (!viewer).then(|| joined(false, vec![(0.5, one(viewer, ROLE_OUTLINER)), (0.5, one(viewer, ROLE_PROPERTIES))]))),
            (0.4, one(viewer, ROLE_COMPOSITE)),
            (0.38, Some(joined(false, vec![(0.5, Some(pane_tabs_active(&[ROLE_VIEWPORT, ROLE_DIAGRAMS], ROLE_VIEWPORT))), (0.5, one(viewer, ROLE_CHECKS))]))),
        ]),
    )
}

/// 🎭️ Shear connection: the stud layout in the centre, the outliner and the properties on the left, the checks over the diagrams, the composite section and the model on the right.
fn shear_connection(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_SHEAR_CONNECTION,
        "Shear connection",
        "Verdübelung",
        "link",
        &SIGNATURE,
        ROLE_STUDS,
        &[ROLE_STUDS, ROLE_OUTLINER, ROLE_PROPERTIES, ROLE_CHECKS, ROLE_DIAGRAMS, ROLE_COMPOSITE, ROLE_VIEWPORT, ROLE_SLAB],
        joined(true, vec![
            (0.22, (!viewer).then(|| joined(false, vec![(0.5, one(viewer, ROLE_OUTLINER)), (0.5, one(viewer, ROLE_PROPERTIES))]))),
            (0.42, one(viewer, ROLE_STUDS)),
            (0.36, Some(joined(false, vec![(0.5, one(viewer, ROLE_CHECKS)), (0.5, tabs(viewer, &[ROLE_DIAGRAMS, ROLE_COMPOSITE, ROLE_VIEWPORT]))]))),
        ]),
    )
}

/// 🎭️ Slabs: the composite slab in the centre, the outliner and the properties on the left, the checks over the diagrams and the model on the right.
fn slabs(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_SLABS,
        "Slabs",
        "Decken",
        "layers",
        &SIGNATURE,
        ROLE_SLAB,
        &[ROLE_SLAB, ROLE_OUTLINER, ROLE_PROPERTIES, ROLE_CHECKS, ROLE_DIAGRAMS, ROLE_VIEWPORT, ROLE_COMPOSITE, ROLE_STUDS],
        joined(true, vec![
            (0.22, (!viewer).then(|| joined(false, vec![(0.5, one(viewer, ROLE_OUTLINER)), (0.5, one(viewer, ROLE_PROPERTIES))]))),
            (0.42, one(viewer, ROLE_SLAB)),
            (0.36, Some(joined(false, vec![(0.5, one(viewer, ROLE_CHECKS)), (0.5, tabs(viewer, &[ROLE_DIAGRAMS, ROLE_VIEWPORT]))]))),
        ]),
    )
}

/// 🖐️ The workspace of the app (`viewer` false) or of the read-only app (`viewer` true, without the outliner and properties windows it does not declare): Beams is the default mode.
pub fn workspace(viewer: bool) -> Workspace {
    Workspace { variant: VARIANT, modes: vec![beams(viewer), shear_connection(viewer), slabs(viewer)] }
}
//#endregion 🔖️Workspace

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
