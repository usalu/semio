//! 🔑️ The keys of the component and MEP route tools: turn the ghost by 15 degrees either way or by a quarter turn, mirror it, change the family (or the kind of section), raise or lower the elevation, change the system.
//! Each key is offered to the gesture of the addressed window; a window whose tool has no use for the key (any other tool) leaves it alone and writes nothing. The keys write no mutation themselves: they change what the
//! tool places with the next click and show it in the window transient. Back is what the shell sends for Backspace while a gesture runs: it takes the last step back and never deletes the
//! selection. Mirror (Space) with no gesture to take it flips the selected doors and windows, as `flipOpenings` does.

use crate::editor::bim::gestures::{run_key, shown_selection};
use semio_s_artifact_bim_model_move_storey::editor::bim::commands::flip_openings::{flipped, handle as flip, FlipOpenings};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::GestureKey;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};

/// 📐️ The turn of one rotate key, 15 degrees in radians.
pub const TURN: f64 = std::f64::consts::PI / 12.0;
/// 📐️ The turn of the quarter-turn key in radians.
pub const QUARTER: f64 = std::f64::consts::FRAC_PI_2;

/// 🔑️ A command that is one key of a gesture.
pub trait Keyed {
    const KEY: GestureKey;
}

macro_rules! keyed {
    ($($payload:ident => $keyword:literal, $key:expr;)+) => {
        $(
            #[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
            #[dsl(keyword = $keyword)]
            pub struct $payload {}

            impl Keyed for $payload {
                const KEY: GestureKey = $key;
            }
        )+
    };
}

keyed! {
    GestureTurn => "gesture-turn", GestureKey::Turn(TURN);
    GestureTurnBack => "gesture-turn-back", GestureKey::Turn(-TURN);
    GestureQuarter => "gesture-quarter", GestureKey::Turn(QUARTER);
    GestureMirror => "gesture-mirror", GestureKey::Mirror;
    GestureNext => "gesture-next", GestureKey::Next;
    GesturePrevious => "gesture-previous", GestureKey::Previous;
    GestureRaise => "gesture-raise", GestureKey::Raise;
    GestureLower => "gesture-lower", GestureKey::Lower;
    GestureSystem => "gesture-system", GestureKey::System;
    GestureBack => "gesture-back", GestureKey::Back;
}

/// ⌨️ The keys of the commands, for the keybinding table: Alt+R and Alt+Shift+R turn, Ctrl+Alt+R is the quarter turn, Alt+M mirrors, Tab and Alt+Shift+N change the family or the section (Shift+Tab always leaves the canvas), Alt+PageUp and Alt+PageDown change the
/// elevation, Alt+T changes the system.
pub const KEYBINDINGS: &[(&str, &str)] = &[("alt+r", "gestureTurn"), ("alt+shift+r", "gestureTurnBack"), ("mod+alt+r", "gestureQuarter"), ("alt+m", "gestureMirror"), ("space", "gestureMirror"), ("tab", "gestureNext"), ("alt+shift+n", "gesturePrevious"), ("alt+pageup", "gestureRaise"), ("alt+pagedown", "gestureLower"), ("alt+t", "gestureSystem")];

pub fn handle<P: Keyed>(_payload: &P, doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    if let Some(emit) = run_key(ctx, doc, P::KEY)? {
        return Ok(emit);
    }
    if P::KEY == GestureKey::Mirror {
        let ids: Vec<String> = shown_selection(ctx, doc.snapshot).into_iter().filter(|id| flipped(doc.snapshot, id, "").is_some()).collect();
        if !ids.is_empty() {
            return flip(&FlipOpenings { ids, axis: String::new() }, doc, cfg, ctx);
        }
    }
    Ok(Emit::default())
}


