//! 🖐️ EN 1992 handcrafted workspace: the modes Sections, Members and Serviceability, their window trees per device class and the four signature windows (RC section designer, strain and stress block, M–N interaction, crack width). One source for the app and the read-only app: the viewer drops the outliner and properties windows it does not declare.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; building blocks: `semio_s_plugin_norm_app_surface::{Workspace, WorkspaceMode, blocks}`.

use semio_s_plugin_norm_app_surface::blocks::{joined, one, tabs};
use semio_s_plugin_norm_app_surface::{Workspace, WorkspaceMode};

//#region 🔖️Ids
pub const VARIANT: &str = "en1992";
pub const MODE_SECTIONS: &str = "sections";
pub const MODE_MEMBERS: &str = "members";
pub const MODE_SERVICEABILITY: &str = "serviceability";
pub const ROLE_OUTLINER: &str = "outliner";
pub const ROLE_PROPERTIES: &str = "properties";
pub const ROLE_VIEWPORT: &str = "viewport";
pub const ROLE_DIAGRAMS: &str = "diagrams";
pub const ROLE_CHECKS: &str = "checks";
pub const ROLE_SECTION: &str = "section";
pub const ROLE_STRAIN: &str = "strain";
pub const ROLE_INTERACTION: &str = "interaction";
pub const ROLE_CRACK: &str = "crack";

/// 🪟️ The windows that draw and edit the domain object of EN 1992 (the RC section, its strain and stress block, the M–N interaction and the crack width), in workspace order.
pub const SIGNATURE: [&str; 4] = [ROLE_SECTION, ROLE_STRAIN, ROLE_INTERACTION, ROLE_CRACK];
//#endregion 🔖️Ids

/// 🎭️ Sections: the RC section designer in the centre, the strain and the interaction beside it, the outliner and the properties on the left.
fn sections(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_SECTIONS,
        "Sections",
        "Querschnitte",
        "layers",
        &SIGNATURE,
        ROLE_SECTION,
        &[ROLE_SECTION, ROLE_STRAIN, ROLE_INTERACTION, ROLE_PROPERTIES, ROLE_OUTLINER, ROLE_CHECKS, ROLE_DIAGRAMS, ROLE_VIEWPORT, ROLE_CRACK],
        joined(true, vec![
            (0.2, (!viewer).then(|| joined(false, vec![(0.45, one(viewer, ROLE_OUTLINER)), (0.55, one(viewer, ROLE_PROPERTIES))]))),
            (0.4, one(viewer, ROLE_SECTION)),
            (0.4, Some(joined(false, vec![(0.55, tabs(viewer, &[ROLE_STRAIN, ROLE_INTERACTION])), (0.45, tabs(viewer, &[ROLE_CHECKS, ROLE_DIAGRAMS, ROLE_VIEWPORT]))]))),
        ]),
    )
}

/// 🎭️ Members: the 3D model of the members over the diagrams, the checks over the section tabs on the right, the outliner and the properties on the left.
fn members(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_MEMBERS,
        "Members",
        "Bauteile",
        "building",
        &SIGNATURE,
        ROLE_VIEWPORT,
        &[ROLE_VIEWPORT, ROLE_OUTLINER, ROLE_PROPERTIES, ROLE_CHECKS, ROLE_DIAGRAMS, ROLE_SECTION, ROLE_STRAIN, ROLE_INTERACTION, ROLE_CRACK],
        joined(true, vec![
            (0.22, (!viewer).then(|| joined(false, vec![(0.5, one(viewer, ROLE_OUTLINER)), (0.5, one(viewer, ROLE_PROPERTIES))]))),
            (0.46, Some(joined(false, vec![(0.64, one(viewer, ROLE_VIEWPORT)), (0.36, one(viewer, ROLE_DIAGRAMS))]))),
            (0.32, Some(joined(false, vec![(0.58, one(viewer, ROLE_CHECKS)), (0.42, tabs(viewer, &[ROLE_SECTION, ROLE_STRAIN, ROLE_INTERACTION]))]))),
        ]),
    )
}

/// 🎭️ Serviceability: the crack width panel in the centre, the diagrams over the model and the outliner beside it, the properties over the checks on the right.
fn serviceability(viewer: bool) -> WorkspaceMode {
    WorkspaceMode::about(
        viewer,
        MODE_SERVICEABILITY,
        "Serviceability",
        "Gebrauchstauglichkeit",
        "activity",
        &SIGNATURE,
        ROLE_CRACK,
        &[ROLE_CRACK, ROLE_DIAGRAMS, ROLE_CHECKS, ROLE_PROPERTIES, ROLE_VIEWPORT, ROLE_OUTLINER, ROLE_SECTION, ROLE_STRAIN, ROLE_INTERACTION],
        joined(true, vec![
            (0.4, one(viewer, ROLE_CRACK)),
            (0.34, Some(joined(false, vec![(0.55, one(viewer, ROLE_DIAGRAMS)), (0.45, tabs(viewer, &[ROLE_VIEWPORT, ROLE_OUTLINER]))]))),
            (0.26, Some(joined(false, vec![(0.45, one(viewer, ROLE_PROPERTIES)), (0.55, one(viewer, ROLE_CHECKS))]))),
        ]),
    )
}

/// 🖐️ The workspace of the app (`viewer` false) or of the read-only app (`viewer` true, without the outliner and properties windows it does not declare): Sections is the default mode.
pub fn workspace(viewer: bool) -> Workspace {
    Workspace { variant: VARIANT, modes: vec![sections(viewer), members(viewer), serviceability(viewer)] }
}
//#endregion 🔖️Workspace

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
