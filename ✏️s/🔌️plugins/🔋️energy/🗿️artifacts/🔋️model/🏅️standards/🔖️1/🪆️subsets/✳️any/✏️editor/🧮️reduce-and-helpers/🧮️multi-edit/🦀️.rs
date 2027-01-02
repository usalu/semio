//! 🧮️ An edit of a selected row reaches every selected row of the same family, as one emission and so one undo step.

use super::*;
use crate::editor_interaction::{catalogue, multi_selection};

/// 🪪️ A property that stays with the row it names: its name and its own vertices.
fn own_property(property: &str) -> bool {
    property == "name" || property.starts_with("vert")
}

/// ✋️ Edits of the primary row only: its own properties, its partner surface, and edits that address a list position.
fn primary_only(command: &EnergyModelEditorCommand) -> bool {
    match command {
        EnergyModelEditorCommand::SetSurfaceProperty { property, value, partner_surface, .. } => own_property(property) || property == "interzonePartner" || (property == "boundary" && (value.trim() == "interzone" || *partner_surface != 0)),
        EnergyModelEditorCommand::SetConstructionProperty { property, .. } => own_property(property) || (property.contains("Layer") && property != "addLayer"),
        EnergyModelEditorCommand::SetEntityField { field, .. } => own_property(field) || field.starts_with("add:") || field.starts_with("remove:") || field.starts_with("air-design:"),
        EnergyModelEditorCommand::SetFenestrationProperty { property, .. }
        | EnergyModelEditorCommand::SetZoneProperty { property, .. }
        | EnergyModelEditorCommand::SetGlazingMaterialProperty { property, .. }
        | EnergyModelEditorCommand::SetLoadProperty { property, .. }
        | EnergyModelEditorCommand::SetShadingProperty { property, .. }
        | EnergyModelEditorCommand::SetHvacProperty { property, .. }
        | EnergyModelEditorCommand::SetSpaceProperty { property, .. }
        | EnergyModelEditorCommand::SetGasMaterialProperty { property, .. }
        | EnergyModelEditorCommand::SetMaterialProperty { property, .. } => own_property(property),
        _ => false,
    }
}

/// 🎯️ The row a property edit addresses, `None` for every command that is not one.
fn target_of(command: &EnergyModelEditorCommand) -> Option<String> {
    match command {
        EnergyModelEditorCommand::SetEntityField { target, .. } => Some(target.clone()),
        EnergyModelEditorCommand::SetSurfaceProperty { surface: id, .. }
        | EnergyModelEditorCommand::SetFenestrationProperty { fenestration: id, .. }
        | EnergyModelEditorCommand::SetZoneProperty { zone: id, .. }
        | EnergyModelEditorCommand::SetGlazingMaterialProperty { material: id, .. }
        | EnergyModelEditorCommand::SetLoadProperty { load: id, .. }
        | EnergyModelEditorCommand::SetShadingProperty { shading: id, .. }
        | EnergyModelEditorCommand::SetHvacProperty { system: id, .. }
        | EnergyModelEditorCommand::SetSpaceProperty { space: id, .. }
        | EnergyModelEditorCommand::SetGasMaterialProperty { material: id, .. }
        | EnergyModelEditorCommand::SetMaterialProperty { material: id, .. }
        | EnergyModelEditorCommand::SetConstructionProperty { construction: id, .. }
        | EnergyModelEditorCommand::SetThermostatSetpoints { thermostat: id, .. } => Some(id.to_string()),
        _ => None,
    }
}

/// 🔁️ The same edit addressed to the row `id`.
fn retargeted(command: &EnergyModelEditorCommand, id: &str) -> Option<EnergyModelEditorCommand> {
    let mut next = command.clone();
    match &mut next {
        EnergyModelEditorCommand::SetEntityField { target, original, .. } => { *target = id.to_string(); *original = None; },
        EnergyModelEditorCommand::SetSurfaceProperty { surface: target, .. }
        | EnergyModelEditorCommand::SetFenestrationProperty { fenestration: target, .. }
        | EnergyModelEditorCommand::SetZoneProperty { zone: target, .. }
        | EnergyModelEditorCommand::SetGlazingMaterialProperty { material: target, .. }
        | EnergyModelEditorCommand::SetLoadProperty { load: target, .. }
        | EnergyModelEditorCommand::SetShadingProperty { shading: target, .. }
        | EnergyModelEditorCommand::SetHvacProperty { system: target, .. }
        | EnergyModelEditorCommand::SetSpaceProperty { space: target, .. }
        | EnergyModelEditorCommand::SetGasMaterialProperty { material: target, .. }
        | EnergyModelEditorCommand::SetMaterialProperty { material: target, .. }
        | EnergyModelEditorCommand::SetConstructionProperty { construction: target, .. } => *target = id.parse().ok()?,
        _ => return None,
    }
    Some(next)
}

/// 🌡️ The setpoint command carries every field, so another thermostat receives only the fields that differ from the
/// primary's stored ones and keeps its own zone and everything else.
fn thermostat_edits(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, others: &[&str]) -> Result<Vec<EnergyModelEditorCommand>, Fault> {
    let EnergyModelEditorCommand::SetThermostatSetpoints { thermostat, heating_schedule, cooling_schedule, heating_throttle_range_k, cooling_throttle_range_k, .. } = command else { return Ok(Vec::new()) };
    let latch = crate::snapshot::state::ProjectionFault::default();
    let view = doc.snapshot.model.read();
    let rows = view.rows(&latch);
    let edits = rows.thermostats.find(|entry| entry.id.0 == *thermostat).map(|primary| {
        others
            .iter()
            .filter_map(|id| id.parse::<u32>().ok())
            .filter_map(|id| rows.thermostats.find(|entry| entry.id.0 == id))
            .map(|other| EnergyModelEditorCommand::SetThermostatSetpoints {
                thermostat: other.id.0,
                zone: other.zone_id.0,
                heating_schedule: if *heating_schedule == primary.heating_setpoint_schedule_id.0 { other.heating_setpoint_schedule_id.0 } else { *heating_schedule },
                cooling_schedule: if *cooling_schedule == primary.cooling_setpoint_schedule_id.0 { other.cooling_setpoint_schedule_id.0 } else { *cooling_schedule },
                heating_throttle_range_k: if *heating_throttle_range_k == primary.heating_throttle_range_k { other.heating_throttle_range_k } else { *heating_throttle_range_k },
                cooling_throttle_range_k: if *cooling_throttle_range_k == primary.cooling_throttle_range_k { other.cooling_throttle_range_k } else { *cooling_throttle_range_k },
            })
            .collect()
    });
    latch.finish().map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("energy.model.projection"), error.to_string()))?;
    Ok(edits.unwrap_or_default())
}

/// 👯️ The edits the other selected rows of the primary's family receive.
fn peer_edits(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, selection: &[String]) -> Result<Vec<EnergyModelEditorCommand>, Fault> {
    let Some(primary) = target_of(command).filter(|id| !primary_only(command) && selection.contains(id)) else { return Ok(Vec::new()) };
    let view = doc.snapshot.model.read();
    let Some((family, _)) = catalogue::resolve(&view, &primary) else { return Ok(Vec::new()) };
    let others: Vec<&str> = multi_selection::peers(&view, family, selection).into_iter().filter(|id| *id != primary).collect();
    match command {
        EnergyModelEditorCommand::SetThermostatSetpoints { .. } => thermostat_edits(command, doc, &others),
        _ => Ok(others.into_iter().filter_map(|id| retargeted(command, id)).collect()),
    }
}

/// 🧺️ [`reduce`] for the addressed row and, when that row is selected, for every other selected row of its family.
/// One refused row refuses the whole edit.
pub(crate) fn reduce_selected(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, view_state: Option<&semio_plugin::ViewModel>, selection: &[String]) -> Result<Emit<EnergyModelMutation, EnergyModelConfigMutation>, Fault> {
    let mut emit = reduce(command, doc, view_state)?;
    if emit.artifact_mutations.is_empty() && matches!(command, EnergyModelEditorCommand::SetEntityField { original: Some(_), .. }) { return Ok(emit); }
    for edit in peer_edits(command, doc, selection)? {
        emit.artifact_mutations.extend(reduce(&edit, doc, view_state)?.artifact_mutations);
    }
    admissible(&emit, doc.snapshot)?;
    Ok(emit)
}

/// 🚦️ The model's own verdict on the first step of an edit, asked before it is published: a refusal found later reaches the
/// person without its reason. Later steps are judged against the steps before them and are left to the publication.
pub(crate) fn admissible(emit: &Emit<EnergyModelMutation, EnergyModelConfigMutation>, snapshot: &EnergyModelSnapshot) -> Result<(), Fault> {
    emit.artifact_mutations.first().map_or(Ok(()), |step| admitted(step, snapshot))
}

/// 🚦️ [`admissible`] for one step; the worst message of a refused one names its code.
pub(crate) fn admitted(step: &EnergyModelMutation, snapshot: &EnergyModelSnapshot) -> Result<(), Fault> {
    use protocol::{ColdMutation as _, MutationDiff as _};
    let (outcome, refused) = match step.diff(snapshot).admit() {
        protocol::MutationAdmission::Admitted(outcome) => (outcome, false),
        protocol::MutationAdmission::Refused(outcome) => (outcome, true),
    };
    let (diff, messages) = outcome.into_parts();
    protocol::MutationDiff::<EnergyModelSnapshot>::retire_cold(diff);
    match messages.into_iter().max_by_key(|message| message.level).filter(|_| refused) {
        Some(message) => Err(Fault::new(FaultOrigin::App, message.code, message.message)),
        None => Ok(()),
    }
}

#[cfg(test)]
#[test]
fn retargeted_ip_edit_does_not_apply_primary_baseline_to_peers() {
    let command = EnergyModelEditorCommand::SetEntityField {
        target: "64".into(), field: "design_flow_m3_s".into(), value: "2".into(),
        typed: Some("3".into()), held: Some("1".into()), unit: Some("airFlowHourly".into()), original: Some("0.1".into()),
    };
    let peer = retargeted(&command, "65").unwrap();
    assert!(matches!(peer, EnergyModelEditorCommand::SetEntityField { target, original: None, value, .. } if target == "65" && value == "2"));
}
