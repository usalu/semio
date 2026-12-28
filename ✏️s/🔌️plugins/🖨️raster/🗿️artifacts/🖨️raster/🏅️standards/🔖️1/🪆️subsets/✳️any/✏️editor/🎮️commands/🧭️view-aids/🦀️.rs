//! 🧭️ Raster view-aid commands: rulers, grid, guide visibility and snapping as session settings, and the document's guides.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

/// 🏷️ A view-aid refusal under its named code `raster.<area>.<name>`.
fn raster_fault(code: &'static str) -> semio_plugin::Fault {
    semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), code)
}

/// 🗂️ `(id, [English, German] name, [English, German] description, category)` of the commands `app-assembly` declares.
pub const RASTER_VIEW_AID_COMMANDS: &[(&str, [&str; 2], [&str; 2], &str)] = &[
    ("setViewAid", ["Set View Aid", "Ansichtshilfe festlegen"], ["Switches rulers, grid, guides, snapping or auto-select, or sets the grid spacing, for this session.", "Schaltet Lineale, Raster, Hilfslinien, Einrasten oder die automatische Ebenenwahl um oder legt den Rasterabstand fest, für diese Sitzung."], "view"),
    ("addGuide", ["Add Guide", "Hilfslinie hinzufügen"], ["Adds a horizontal or vertical guide at a position in pixels. Undo removes it.", "Legt eine horizontale oder vertikale Hilfslinie an einer Pixelposition an. Rückgängig entfernt sie."], "document"),
    ("moveGuide", ["Move Guide", "Hilfslinie verschieben"], ["Moves a guide to another position. Undo restores it.", "Verschiebt eine Hilfslinie an eine andere Position. Rückgängig stellt sie wieder her."], "document"),
    ("removeGuide", ["Remove Guide", "Hilfslinie entfernen"], ["Removes one guide. Undo restores it.", "Entfernt eine Hilfslinie. Rückgängig stellt sie wieder her."], "document"),
    ("clearGuides", ["Clear Guides", "Hilfslinien löschen"], ["Removes every guide of the document. Undo restores them.", "Entfernt alle Hilfslinien des Dokuments. Rückgängig stellt sie wieder her."], "document"),
];

/// 📐️ The guide edits as list rewrites, each one `change-guides` guarded by the list it read.
pub mod guides {
    use crate::raster_fault;
    use semio_plugin::{Emit, Fault};
    use semio_s_artifact_raster_raster_editor_session::config::RasterConfigMutation;
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_model::{validate_raster_guides, RasterGuide, RasterGuideAxis};
    use semio_s_artifact_raster_raster_mutations::RasterMutation;
    use semio_s_artifact_raster_raster_mutations_layer_props::change_guides::ChangeGuides;

    /// ➕️ The list with one more guide on `axis` (`horizontal` or `vertical`).
    pub fn added(guides: &[RasterGuide], axis: &str, position: f64) -> Result<Vec<RasterGuide>, &'static str> {
        let axis = match axis {
            "horizontal" => RasterGuideAxis::Horizontal,
            "vertical" => RasterGuideAxis::Vertical,
            _ => return Err("raster.guide.axis"),
        };
        let mut next = guides.to_vec();
        next.push(RasterGuide { axis, position });
        validate_raster_guides(&next)?;
        Ok(next)
    }

    /// 🚚️ The list with guide `index` at `position`.
    pub fn moved(guides: &[RasterGuide], index: u32, position: f64) -> Result<Vec<RasterGuide>, &'static str> {
        let mut next = guides.to_vec();
        next.get_mut(index as usize).ok_or("raster.guide.missing")?.position = position;
        validate_raster_guides(&next)?;
        Ok(next)
    }

    /// 🗑️ The list without guide `index`.
    pub fn removed(guides: &[RasterGuide], index: u32) -> Result<Vec<RasterGuide>, &'static str> {
        let mut next = guides.to_vec();
        if index as usize >= next.len() {
            return Err("raster.guide.missing");
        }
        next.remove(index as usize);
        Ok(next)
    }

    /// 📝️ Emits the change from the document's guides to `next`; nothing when they are equal.
    pub(crate) fn emit(document: &RasterSnapshot, next: Result<Vec<RasterGuide>, &'static str>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        let guides = next.map_err(raster_fault)?;
        if guides == document.guides {
            return Ok(Emit::default());
        }
        Ok(Emit::mutations(vec![RasterMutation::ChangeGuides(ChangeGuides { expected: document.guides.clone(), guides })]))
    }
}

pub mod commands {
    pub mod add_guide {
        use semio_framework_value_derive::{FromValue, ToValue};
        use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
        use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
        use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
        use semio_s_artifact_raster_raster_mutations::RasterMutation;

        /// ➕️ Adds a guide at `value` document pixels.
        #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
        #[dsl(keyword = "add-guide")]
        pub struct AddGuide {
            pub axis: String,
            pub value: f64,
        }

        pub fn handle(payload: &AddGuide, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
            crate::guides::emit(doc.snapshot, crate::guides::added(&doc.snapshot.guides, &payload.axis, payload.value))
        }
    }

    pub mod move_guide {
        use semio_framework_value_derive::{FromValue, ToValue};
        use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
        use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
        use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
        use semio_s_artifact_raster_raster_mutations::RasterMutation;

        /// 🚚️ Moves guide `index` to `value` document pixels.
        #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
        #[dsl(keyword = "move-guide")]
        pub struct MoveGuide {
            pub index: u32,
            pub value: f64,
        }

        pub fn handle(payload: &MoveGuide, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
            crate::guides::emit(doc.snapshot, crate::guides::moved(&doc.snapshot.guides, payload.index, payload.value))
        }
    }

    pub mod remove_guide {
        use semio_framework_value_derive::{FromValue, ToValue};
        use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
        use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
        use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
        use semio_s_artifact_raster_raster_mutations::RasterMutation;

        /// 🗑️ Removes guide `index`.
        #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
        #[dsl(keyword = "remove-guide")]
        pub struct RemoveGuide {
            pub index: u32,
        }

        pub fn handle(payload: &RemoveGuide, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
            crate::guides::emit(doc.snapshot, crate::guides::removed(&doc.snapshot.guides, payload.index))
        }
    }

    pub mod clear_guides {
        use semio_framework_value_derive::{FromValue, ToValue};
        use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
        use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
        use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
        use semio_s_artifact_raster_raster_mutations::RasterMutation;

        /// 🧹️ Removes every guide.
        #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
        #[dsl(keyword = "clear-guides")]
        pub struct ClearGuides {}

        pub fn handle(_payload: &ClearGuides, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
            crate::guides::emit(doc.snapshot, Ok(Vec::new()))
        }
    }

    pub mod set_view_aid {
        use crate::raster_fault;
        use semio_framework_value_derive::{FromValue, ToValue};
        use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
        use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation, RasterViewAids};
        use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
        use semio_s_artifact_raster_raster_mutations::RasterMutation;

        #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
        #[dsl(keyword = "view-aid")]
        pub struct SetViewAid {
            pub field: String,
            pub value: String,
        }

        /// 🎛️ The settings after writing one field: a switch takes `true`, `false` or `toggle`, the grid spacing a whole number of pixels.
        pub fn apply(aids: &RasterViewAids, field: &str, value: &str) -> Option<RasterViewAids> {
            let mut next = aids.clone();
            if field == "gridSpacing" {
                next.grid_spacing = value.parse::<f64>().ok().filter(|spacing| spacing.fract() == 0.0 && (1.0..=16_384.0).contains(spacing))? as u32;
                return Some(next);
            }
            let switch = match field {
                "rulers" => &mut next.rulers,
                "grid" => &mut next.grid,
                "guides" => &mut next.guides,
                "snapping" => &mut next.snapping,
                "autoSelect" => &mut next.auto_select,
                _ => return None,
            };
            *switch = match value {
                "toggle" => !*switch,
                "true" => true,
                "false" => false,
                _ => return None,
            };
            Some(next)
        }

        pub fn handle(payload: &SetViewAid, _doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
            let aids = apply(&cfg.snapshot.view_aids, &payload.field, &payload.value).ok_or_else(|| raster_fault("raster.view-aid.invalid"))?;
            Ok(Emit::config(vec![RasterConfigMutation::SetViewAids(aids)]))
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
