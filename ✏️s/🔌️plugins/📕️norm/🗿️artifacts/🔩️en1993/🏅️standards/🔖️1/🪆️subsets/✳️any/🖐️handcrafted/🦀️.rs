//! 🖐️ EN 1993 handcrafted workspace: the modes Members, Connections and Stability, their window trees per device class and the three signature windows (profile with its section class, buckling curve, bolted connection). One source for the app and the read-only app: the viewer drops the outliner and properties windows it does not declare.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; building blocks: `semio_s_plugin_norm_app_surface::{Workspace, WorkspaceMode, blocks}`.

use semio_s_plugin_norm_app_surface::blocks::{joined, one, tabs};
use semio_s_plugin_norm_app_surface::{pane_tabs_active, Workspace, WorkspaceMode};

//#region 🔖️Ids
pub const VARIANT: &str = "en1993";
pub const MODE_MEMBERS: &str = "members";
pub const MODE_CONNECTIONS: &str = "connections";
pub const MODE_STABILITY: &str = "stability";
pub const ROLE_OUTLINER: &str = "outliner";
pub const ROLE_PROPERTIES: &str = "properties";
pub const ROLE_VIEWPORT: &str = "viewport";
pub const ROLE_DIAGRAMS: &str = "diagrams";
pub const ROLE_CHECKS: &str = "checks";
pub const ROLE_PROFILE: &str = "profile";
pub const ROLE_BUCKLING: &str = "buckling";
pub const ROLE_CONNECTION: &str = "connection";

/// 🪟️ The windows that draw and edit the domain object of EN 1993 (the profile with its section classes, the buckling curve with the χ point and the bolted connection layout), in workspace order.
pub const SIGNATURE: [&str; 3] = [ROLE_PROFILE, ROLE_BUCKLING, ROLE_CONNECTION];
//#endregion 🔖️Ids

/// 🎭️ Members: the profile view in the centre, the outliner and the properties on the left, the 3D model and the diagrams over the checks on the right.
fn members(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_MEMBERS,
        "Members",
        "Bauteile",
        "building",
        &SIGNATURE,
        ROLE_PROFILE,
        &[ROLE_PROFILE, ROLE_OUTLINER, ROLE_PROPERTIES, ROLE_CHECKS, ROLE_DIAGRAMS, ROLE_VIEWPORT, ROLE_BUCKLING, ROLE_CONNECTION],
        joined(true, vec![
            (0.22, (!viewer).then(|| joined(false, vec![(0.5, one(viewer, ROLE_OUTLINER)), (0.5, one(viewer, ROLE_PROPERTIES))]))),
            (0.38, one(viewer, ROLE_PROFILE)),
            (0.4, Some(joined(false, vec![(0.5, Some(pane_tabs_active(&[ROLE_VIEWPORT, ROLE_DIAGRAMS], ROLE_VIEWPORT))), (0.5, one(viewer, ROLE_CHECKS))]))),
        ]),
    )
}

/// 🎭️ Connections: the bolt layout in the centre, the outliner and the properties on the left, the checks over the diagrams and the model on the right.
fn connections(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_CONNECTIONS,
        "Connections",
        "Anschlüsse",
        "link",
        &SIGNATURE,
        ROLE_CONNECTION,
        &[ROLE_CONNECTION, ROLE_OUTLINER, ROLE_PROPERTIES, ROLE_CHECKS, ROLE_DIAGRAMS, ROLE_VIEWPORT, ROLE_PROFILE, ROLE_BUCKLING],
        joined(true, vec![
            (0.24, (!viewer).then(|| joined(false, vec![(0.45, one(viewer, ROLE_OUTLINER)), (0.55, one(viewer, ROLE_PROPERTIES))]))),
            (0.4, one(viewer, ROLE_CONNECTION)),
            (0.36, Some(joined(false, vec![(0.5, one(viewer, ROLE_CHECKS)), (0.5, tabs(viewer, &[ROLE_DIAGRAMS, ROLE_VIEWPORT]))]))),
        ]),
    )
}

/// 🎭️ Stability: the buckling curve chart in the centre, the diagrams over the model and the outliner beside it, the properties over the checks on the right.
fn stability(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_STABILITY,
        "Stability",
        "Stabilität",
        "activity",
        &SIGNATURE,
        ROLE_BUCKLING,
        &[ROLE_BUCKLING, ROLE_DIAGRAMS, ROLE_CHECKS, ROLE_PROPERTIES, ROLE_OUTLINER, ROLE_VIEWPORT, ROLE_PROFILE, ROLE_CONNECTION],
        joined(true, vec![
            (0.42, one(viewer, ROLE_BUCKLING)),
            (0.34, Some(joined(false, vec![(0.55, one(viewer, ROLE_DIAGRAMS)), (0.45, tabs(viewer, &[ROLE_VIEWPORT, ROLE_OUTLINER]))]))),
            (0.24, Some(joined(false, vec![(0.45, one(viewer, ROLE_PROPERTIES)), (0.55, one(viewer, ROLE_CHECKS))]))),
        ]),
    )
}

/// 🖐️ The workspace of the app (`viewer` false) or of the read-only app (`viewer` true, without the outliner and properties windows it does not declare): Members is the default mode.
pub fn workspace(viewer: bool) -> Workspace {
    Workspace { variant: VARIANT, modes: vec![members(viewer), connections(viewer), stability(viewer)] }
}
//#endregion 🔖️Workspace

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
