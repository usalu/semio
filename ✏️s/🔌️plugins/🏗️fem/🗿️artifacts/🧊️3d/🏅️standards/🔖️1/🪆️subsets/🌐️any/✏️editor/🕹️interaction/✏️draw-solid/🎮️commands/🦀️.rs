//! 🎮️ Window-authorized drawing actions shared by the shell input and retained reducer.

use super::{DIALOG, UTILITY, transient::{DraftMutation, DraftOwner, DraftWindow, SetFootprintDraft}};
use super::super::{Fem3dMutation, Fem3dSnapshot};
use semio_framework_dsl_record_derive::DslRecord;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, ViewModel, WindowTransientMutation, WindowTransientSnapshot};

#[derive(Clone, Debug, PartialEq, DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[dsl(keyword = "world-pointer-down")]
pub struct DrawSolidPoint {
    pub position: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[dsl(keyword = "world-pointer-cancel")]
pub struct CancelSolidDraft {
    pub pane: Option<String>,
}

#[derive(Clone, Debug, PartialEq, DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[dsl(keyword = "finish-solid-ring")]
pub struct FinishSolidRing {
    pub pane: Option<String>,
}

#[derive(Clone, Debug, PartialEq, DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[dsl(keyword = "finish-drawn-solid")]
pub struct FinishDrawnSolid {
    pub pane: Option<String>,
}

#[derive(Clone, Debug, PartialEq, DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-solid-draft-plane")]
pub struct SetSolidDraftPlane {
    pub field: String,
    pub value: String,
    pub pane: Option<String>,
}

pub(crate) enum Edit<'a> {
    Point(&'a DrawSolidPoint),
    Cancel(&'a CancelSolidDraft),
    Ring(&'a FinishSolidRing),
    Solid(&'a FinishDrawnSolid),
    Plane(&'a SetSolidDraftPlane),
}

pub(crate) struct Reduction {
    pub(crate) emit: Emit<Fem3dMutation, NoConfigMutation>,
    pub(crate) transient: Vec<WindowTransientMutation>,
}

/// 🪟️ Refuses payloads attempting to redirect a drawing input to a different pane.
pub(crate) fn addressed_window<'a>(edit: &Edit<'_>, view: Option<&'a ViewModel>) -> Result<&'a str, Fault> {
    let view = view.ok_or_else(|| Fault::from("fem3d.draw-solid.window-required"))?;
    if matches!(edit, Edit::Point(_)) && view.window_id.is_none() {
        return Err(Fault::from("fem3d.draw-solid.window-required"));
    }
    let (window, kind) = super::super::focus_entity::addressed_window(view)?;
    let pane = match edit {
        Edit::Point(_) => None,
        Edit::Plane(edit) => edit.pane.as_deref(),
        Edit::Cancel(edit) => edit.pane.as_deref(),
        Edit::Ring(edit) => edit.pane.as_deref(),
        Edit::Solid(edit) => edit.pane.as_deref(),
    };
    if kind != super::super::window_model::FEM3D_WINDOW_MODEL || pane.is_some_and(|pane| pane != window) {
        return Err(Fault::from("fem3d.draw-solid.window-mismatch"));
    }
    if !matches!(edit, Edit::Cancel(_)) && view.window_utility(Some(window)) != Some(UTILITY) {
        return Err(Fault::from("fem3d.draw-solid.inactive"));
    }
    Ok(window)
}

/// 🔐️ The ordinary command surface cannot mutate an unbound draft.
pub fn handle<T>(_payload: &T, _doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    Err(Fault::from("fem3d.draw-solid.window-transient-required"))
}

/// ✏️ Applies one gesture against the exact captured Model window draft.
pub(crate) fn reduce(edit: Edit<'_>, view: Option<&ViewModel>, captured: Option<&WindowTransientSnapshot>) -> Result<Reduction, Fault> {
    let window = addressed_window(&edit, view)?;
    let captured = captured.filter(|snapshot| snapshot.window_id() == window && snapshot.window_kind_id() == super::super::window_model::FEM3D_WINDOW_MODEL)
        .ok_or_else(|| Fault::from("fem3d.draw-solid.window-transient-required"))?;
    let default = DraftWindow::default();
    let before = captured.get::<DraftOwner>().unwrap_or(&default);
    let mut next = before.clone();
    let mut effects = Vec::new();
    match edit {
        Edit::Point(input) => { next.draft.click(next.axis, next.coordinate, input.position)?; }
        Edit::Cancel(_) => next.draft = Default::default(),
        Edit::Ring(_) => next.draft.finish_ring()?,
        Edit::Solid(_) => {
            let args = std::mem::take(&mut next.draft).finish(next.axis, next.coordinate)?;
            effects.push(semio_framework::kernel::Effect::OpenDialog {
                req: semio_plugin::RequestId(151),
                dialog_id: DIALOG.into(),
                args: Some(args),
            });
        }
        Edit::Plane(option) => next.set_plane_field(&option.field, &option.value)?,
    }
    if before == &next && effects.is_empty() {
        return Ok(Reduction { emit: Emit { ui_scope: UiDirtyScope::None, ..Default::default() }, transient: Vec::new() });
    }
    let mutation = WindowTransientMutation::of::<DraftOwner>(window, DraftMutation::SetFootprintDraft(SetFootprintDraft { window: next }));
    let ui_scope = UiDirtyScope::Partial {
        window_bodies: vec![super::super::window_model::FEM3D_BODY_MODEL.into()],
        panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false,
    };
    Ok(Reduction { emit: Emit { effects, ui_scope, ..Default::default() }, transient: vec![mutation] })
}
