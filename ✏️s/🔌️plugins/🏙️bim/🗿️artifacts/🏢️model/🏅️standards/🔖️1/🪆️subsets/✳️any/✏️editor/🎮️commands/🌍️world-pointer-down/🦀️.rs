//! 🌍️ `worldPointerDown`: a press in the 3D window while a drawing utility holds an engagement session: the host ray-casts the ground and sends the point. It is the click of the
//! click-click tools (walls, columns, beams, slabs, railings, stairs, spaces, grid lines, openings and the transforms) and the start of a press-drag; the pointer position is a point
//! of the working plane of the storey in metres, `unitsPerPixel` says how many of those metres one screen pixel covers, so snapping and picking reach as far as in the plan.

use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolEvent;
use crate::editor::bim::gestures::run;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};

/// 🖱️ Declares the payload of a 3D pointer command: the pane, the world point on the working plane, the metres per screen pixel and the held modifiers, with `raw()` for the gesture entry.
macro_rules! world_pointer {
    ($(#[$meta:meta])* $name:ident, $keyword:literal) => {
        $(#[$meta])*
        #[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
        #[value(default)]
        #[dsl(keyword = $keyword)]
        pub struct $name {
            pub pane: String,
            pub position: Vec<f64>,
            pub units_per_pixel: f64,
            pub shift_key: bool,
            pub ctrl_key: bool,
            pub alt_key: bool,
            pub meta_key: bool,
        }

        impl $name {
            pub fn raw(&self) -> crate::editor::bim::gestures::Raw {
                crate::editor::bim::gestures::Raw {
                    modifiers: semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Modifiers { shift: self.shift_key, ctrl: self.ctrl_key, alt: self.alt_key, meta: self.meta_key },
                    ground: crate::editor::bim::commands::world_pointer_down::ground_of(&self.position),
                    pixel: Some(self.units_per_pixel).filter(|metres| metres.is_finite() && *metres > 0.0),
                    ..Default::default()
                }
            }
        }
    };
}

pub(crate) use world_pointer;

world_pointer! {
    /// 🌍️ The press on the working plane.
    WorldPointerDown, "world-pointer-down"
}

/// 🌍️ The plan point of a ray-cast ground position `[x, y, z]`; none when the host sent no usable point.
pub fn ground_of(position: &[f64]) -> Option<[f64; 2]> {
    match position {
        [x, y, ..] if x.is_finite() && y.is_finite() => Some([*x, *y]),
        _ => None,
    }
}

pub fn handle(payload: &WorldPointerDown, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let raw = payload.raw();
    if raw.ground.is_none() {
        return Ok(Emit::default());
    }
    run(ctx, doc, |pointer| ToolEvent::Down(*pointer), &raw)
}


