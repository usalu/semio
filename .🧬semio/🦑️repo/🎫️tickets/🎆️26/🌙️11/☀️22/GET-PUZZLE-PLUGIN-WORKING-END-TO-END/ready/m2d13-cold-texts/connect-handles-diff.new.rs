//! 🌐️ whole-snapshot capture). No-op when the id already exists in `base`. A payload that states a `tolerance` connects
//! 🔺️ Sparse diff builder for `ConnectHandles` — an exact ordered insert (never a
//! on any base and warns `mutation.precondition-drifted` where its two handles are no longer within it.
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dDiff;
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dEdgesDelta;
use {crate::standards::v1::subsets::any::schema::records::Puzzle2dEdge, crate::Puzzle2dSnapshot};
use {crate::standards::v1::subsets::any::schema::records::puzzle2d_finite, crate::standards::v1::subsets::any::schema::puzzle2d_handle_distance};


//#region 🔖️Diff
pub fn diff(payload: &super::ConnectHandles, base: &Puzzle2dSnapshot) -> protocol::MutationOutcome<Puzzle2dDiff> {
    if let Err(reason) = puzzle2d_finite(&[("gap", payload.gap), ("shift", payload.shift), ("rise", payload.rise), ("rotation", payload.rotation), ("turn", payload.turn), ("tilt", payload.tilt), ("x", payload.x), ("y", payload.y), ("tolerance", payload.tolerance.unwrap_or(0.0))]) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, vec![payload.id.to_string_owner()]);
    }
    if payload.tolerance.is_some_and(|tolerance| tolerance < 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "tolerance must not be negative", vec![payload.id.to_string_owner()]);
    }
    if base.edges.iter().any(|entry| entry.id == payload.id) {
        return protocol::MutationOutcome::new(Puzzle2dDiff::default()).absorb_messages([protocol::MutationMessage::warning("mutation.no-op", "already connected").at(vec![payload.id.to_string_owner()])]);
    }
    let edge = Puzzle2dEdge {
        id: payload.id.clone(),
        source: payload.source.clone(),
        target: payload.target.clone(),
        edge_kind: payload.edge_kind.clone(),
        gap: payload.gap,
        shift: payload.shift,
        rise: payload.rise,
        rotation: payload.rotation,
        turn: payload.turn,
        tilt: payload.tilt,
        x: payload.x,
        y: payload.y,
        source_tip: payload.source_tip.clone(),
        target_tip: payload.target_tip.clone(),
        visible: None,
        locked: None,
    };
    let index = payload.index.map_or(base.edges.len(), |index| index.min(base.edges.len()));
    let delta = Puzzle2dEdgesDelta::insertion(index, edge);
    protocol::MutationOutcome::new(Puzzle2dDiff { edges: Some(delta), ..Default::default() }).absorb_messages(drift(payload, base))
}

/// 🧲️ The warning of a recorded proximity that no longer holds on `base`: the payload states a `tolerance`, and its two
/// handles lie farther apart than it — or one of them is on no node. Names both handles.
fn drift(payload: &super::ConnectHandles, base: &Puzzle2dSnapshot) -> Option<protocol::MutationMessage> {
    let tolerance = payload.tolerance?;
    let reason = match puzzle2d_handle_distance(base, &payload.source, &payload.target) {
        Some(distance) if distance <= tolerance => return None,
        Some(distance) => format!("handles \"{}\" and \"{}\" are {distance} apart, beyond the tolerance {tolerance} their connection was recorded under", payload.source, payload.target),
        None => format!("handles \"{}\" and \"{}\" are not both on a node, so the tolerance {tolerance} their connection was recorded under cannot hold", payload.source, payload.target),
    };
    Some(protocol::MutationMessage::warning(protocol::OutcomeCode::PreconditionDrifted, reason).at(vec![payload.source.to_string_owner(), payload.target.to_string_owner()]))
}
//#endregion 🔖️Diff
