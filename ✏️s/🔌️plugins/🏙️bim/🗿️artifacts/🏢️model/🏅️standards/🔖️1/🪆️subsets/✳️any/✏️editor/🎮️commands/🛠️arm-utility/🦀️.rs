//! 🛠️ The utility hotkeys: one command per tool, each arming its utility in the addressed window (`Effect::SetActiveUtility`). A utility is host-owned window state, never a document
//! operation, so these commands write no model; they empty the window's entry line and ghost under a new stamp, so nothing of the tool put down stays or returns; the keybinding table binds a key to each (W wall, C column, B beam, S slab, R roof, N window, D door, T stair, L railing,
//! P space, G grid, M measure, V select, E move, Q rotate, Shift+S slab from walls, Shift+W split wall). Arming a utility drops the gesture another utility had in progress.

use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use semio_s_artifact_bim_model_tests::editor::bim::presence::BimPresenceMutation;

/// 🛠️ A command that arms one utility.
pub trait Armed {
    const UTILITY: &'static str;
}

macro_rules! armed {
    ($($payload:ident => $keyword:literal, $utility:literal;)+) => {
        $(
            #[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
            #[dsl(keyword = $keyword)]
            pub struct $payload {}

            impl Armed for $payload {
                const UTILITY: &'static str = $utility;
            }
        )+

        /// 🛠️ The utility every arming command arms, in table order.
        pub const ARMED_UTILITIES: &[&str] = &[$($utility),+];
    };
}

armed! {
    ArmSupport => "arm-support", "support";
    ArmLoadPoint => "arm-load-point", "load-point";
    ArmLoadLine => "arm-load-line", "load-line";
    ArmLoadArea => "arm-load-area", "load-area";
    ArmSelect => "arm-select", "select";
    ArmWall => "arm-wall", "wall";
    ArmWallArc => "arm-wall-arc", "wall-arc";
    ArmCurtainWall => "arm-curtain-wall", "curtain-wall";
    ArmColumn => "arm-column", "column";
    ArmBeam => "arm-beam", "beam";
    ArmBeamArc => "arm-beam-arc", "beam-arc";
    ArmColumnTilt => "arm-column-tilt", "column-tilt";
    ArmCurtainGrid => "arm-curtain-grid", "curtain-grid";
    ArmCurtainCell => "arm-curtain-cell", "curtain-cell";
    ArmSlab => "arm-slab", "slab";
    ArmRoof => "arm-roof", "roof";
    ArmWindow => "arm-window", "window";
    ArmDoor => "arm-door", "door";
    ArmOpening => "arm-opening", "opening";
    ArmStair => "arm-stair", "stair";
    ArmRailing => "arm-railing", "railing";
    ArmRamp => "arm-ramp", "ramp";
    ArmComponent => "arm-component", "component";
    ArmRoute => "arm-route", "route";
    ArmSpace => "arm-space", "space";
    ArmGrid => "arm-grid", "grid";
    ArmMeasure => "arm-measure", "measure";
    ArmMove => "arm-move", "move";
    ArmRotate => "arm-rotate", "rotate";
    ArmSlabWalls => "arm-slab-walls", "slab-walls";
    ArmCeiling => "arm-ceiling", "ceiling";
    ArmCeilingSpace => "arm-ceiling-space", "ceiling-space";
    ArmSplitWall => "arm-split-wall", "split-wall";
    ArmCopy => "arm-copy", "copy";
    ArmMirror => "arm-mirror", "mirror";
    ArmArray => "arm-array", "array";
    ArmArrayRadial => "arm-array-radial", "array-radial";
    ArmOffset => "arm-offset", "offset";
    ArmTrim => "arm-trim", "trim";
    ArmExtend => "arm-extend", "extend";
    ArmAlign => "arm-align", "align";
    ArmSplit => "arm-split", "split";
    ArmPaste => "arm-paste", "paste";
    ArmCorner => "arm-corner", "corner";
    ArmMatch => "arm-match", "match";
    ArmFillet => "arm-fillet", "fillet";
    ArmDimension => "arm-dimension", "dimension";
    ArmTag => "arm-tag", "tag";
    ArmTextNote => "arm-text-note", "text-note";
    ArmLeader => "arm-leader", "leader";
    ArmSweep => "arm-sweep", "sweep";
    ArmViewport => "arm-viewport", "viewport";
    ArmDrawSection => "arm-draw-section", "draw-section";
    ArmDrawElevation => "arm-draw-elevation", "draw-elevation";
}

pub fn handle<P: Armed>(_payload: &P, _doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let mut emit = Emit::default();
    if let Some(window) = ctx.view.as_ref().and_then(|view| view.window_id.clone()) {
        emit.effects.push(Effect::SetActiveUtility { window_id: window, utility_id: P::UTILITY.to_string() });
    }
    ctx.end_entry();
    ctx.drop_ghost();
    if !ctx.presence.engagement_input.is_empty() {
        ctx.presence_out.push(BimPresenceMutation::Typed { engagement_input: String::new() });
    }
    Ok(emit)
}


