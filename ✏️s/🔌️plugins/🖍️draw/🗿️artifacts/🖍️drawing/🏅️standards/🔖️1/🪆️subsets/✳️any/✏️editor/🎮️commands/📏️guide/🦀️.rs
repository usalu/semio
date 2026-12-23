//! 📏️ Ruler guide commands: each one is one undoable document step.
use semio_s_artifact_draw_drawing_editor_tool::{prepare_identity, DrawingSession};
use semio_s_artifact_draw_drawing_metadata::create_guide::mutation::create_guide;
use semio_s_artifact_draw_drawing_metadata::delete_guide::mutation::delete_guide;
use semio_s_artifact_draw_drawing_metadata::move_guide::mutation::move_guide;
use semio_s_artifact_draw_drawing_metadata::set_guide_locked::mutation::set_guide_locked;
use semio_s_artifact_draw_drawing_model::guide::{DrawingGuide, DrawingGuideAxis, DRAWING_GUIDE_LIMIT, DRAWING_GUIDE_POSITION_MAXIMUM};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

fn found(document: &DrawingSnapshot, id: &str) -> Result<DrawingGuide, Fault> {
    document.guides.get(&id.to_string()).copied().ok_or_else(|| Fault::from("drawing.guide.missing"))
}

fn editable(document: &DrawingSnapshot, id: &str) -> Result<DrawingGuide, Fault> {
    let guide = found(document, id)?;
    if guide.locked { Err(Fault::from("drawing.guide.locked")) } else { Ok(guide) }
}

fn reachable(value: f64) -> Result<f64, Fault> {
    if value.is_finite() && value.abs() <= DRAWING_GUIDE_POSITION_MAXIMUM { Ok(value) } else { Err(Fault::from("drawing.guide.position")) }
}

fn axis_of(value: &str) -> Result<DrawingGuideAxis, Fault> {
    DrawingGuideAxis::parse(value).map_err(|_| Fault::from("drawing.operation.unknown"))
}

/// 🎯️ Where a guide added without a position goes: the middle of the artboard, else the origin.
pub fn default_position(document: &DrawingSnapshot, axis: DrawingGuideAxis) -> f64 {
    document.artboard.as_ref().map_or(0.0, |artboard| [artboard.width, artboard.height][axis.index()] / 2.0)
}

/// ➕️ The event that adds the guide `id`.
pub fn plan_add(document: &DrawingSnapshot, id: &str, axis: &str, value: Option<f64>) -> Result<Vec<DrawingMutation>, Fault> {
    let axis = axis_of(axis)?;
    if document.guides.len() >= DRAWING_GUIDE_LIMIT { return Err(Fault::from("drawing.guide.too-many")); }
    let position = reachable(value.unwrap_or_else(|| default_position(document, axis)))?;
    Ok(vec![create_guide(id.into(), axis, position, false)])
}

/// ↔️ The events that place guide `id` at `value`; another direction replaces the guide under the same identity.
pub fn plan_move(document: &DrawingSnapshot, id: &str, axis: Option<&str>, value: f64) -> Result<Vec<DrawingMutation>, Fault> {
    let guide = editable(document, id)?;
    let value = reachable(value)?;
    let axis = axis.map(axis_of).transpose()?.unwrap_or(guide.axis);
    Ok(if axis != guide.axis {
        vec![delete_guide(id.into()), create_guide(id.into(), axis, value, false)]
    } else if value != guide.position {
        vec![move_guide(id.into(), value)]
    } else {
        Vec::new()
    })
}

/// 🗑️ The event that deletes guide `id`.
pub fn plan_remove(document: &DrawingSnapshot, id: &str) -> Result<Vec<DrawingMutation>, Fault> {
    editable(document, id)?;
    Ok(vec![delete_guide(id.into())])
}

/// 🔐️ The event that locks or unlocks guide `id`; an absent value toggles.
pub fn plan_lock(document: &DrawingSnapshot, id: &str, locked: Option<bool>) -> Result<Vec<DrawingMutation>, Fault> {
    let guide = found(document, id)?;
    let locked = locked.unwrap_or(!guide.locked);
    Ok(if locked == guide.locked { Vec::new() } else { vec![set_guide_locked(id.into(), locked)] })
}

/// 🧹️ One delete per unlocked guide the author sees, so a guide added meanwhile by someone else stays.
pub fn plan_clear(document: &DrawingSnapshot) -> Result<Vec<DrawingMutation>, Fault> {
    let events: Vec<DrawingMutation> = document.guides.iter().filter(|(_, guide)| !guide.locked).map(|(id, _)| delete_guide(id.to_string().into())).collect();
    if events.is_empty() && !document.guides.is_empty() { return Err(Fault::from("drawing.guide.all-locked")); }
    Ok(events)
}

pub mod add_guide {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "guide-add")]
    pub struct AddGuide { pub axis: String, #[value(default, skip_serializing_if = "Option::is_none")] pub value: Option<f64> }
    /// 📏️ `guide-add`.
    pub fn handle(payload: &AddGuide, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let operation = doc.operation()?;
        let identity = session.with_identity_control(|control| prepare_identity(doc.snapshot, "guide", operation, control))?;
        let id = identity.into_key().to_string_owner();
        Ok(Emit::mutations(plan_add(doc.snapshot, &id, &payload.axis, payload.value)?))
    }
}

pub mod move_guide {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "guide-move")]
    pub struct MoveGuide { pub id: String, pub value: f64, #[value(default, skip_serializing_if = "Option::is_none")] pub axis: Option<String> }
    /// 📏️ `guide-move`.
    pub fn handle(payload: &MoveGuide, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        Ok(Emit::mutations(plan_move(doc.snapshot, &payload.id, payload.axis.as_deref(), payload.value)?))
    }
}

pub mod remove_guide {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "guide-remove")]
    pub struct RemoveGuide { pub id: String }
    /// 📏️ `guide-remove`.
    pub fn handle(payload: &RemoveGuide, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        Ok(Emit::mutations(plan_remove(doc.snapshot, &payload.id)?))
    }
}

pub mod lock_guide {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "guide-lock")]
    pub struct LockGuide { pub id: String, #[value(default, skip_serializing_if = "Option::is_none")] pub locked: Option<bool> }
    /// 📏️ `guide-lock`.
    pub fn handle(payload: &LockGuide, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        Ok(Emit::mutations(plan_lock(doc.snapshot, &payload.id, payload.locked)?))
    }
}

pub mod clear_guides {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "guides-clear")]
    pub struct ClearGuides {}
    /// 📏️ `guides-clear`.
    pub fn handle(_payload: &ClearGuides, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        Ok(Emit::mutations(plan_clear(doc.snapshot)?))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
