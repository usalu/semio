//! 📏️ Pure linear gesture projection and guarded edits.

use crate::scene;
use crate::schema::{mutations::Nest2dMutation, snapshot::{validate_linear, validate_linear_pin_projection, Nest2dLinearElement, Nest2dLinearSnapshot, Nest2dSnapshot}};
use crate::schema::{mutations::change_linear::{LinearCurveEdit, LinearPinChange, SetLinearCurve, SetLinearPins}, snapshot::linear_curve_identity};
use std::collections::{BTreeMap, BTreeSet};

fn linear_key(id: &str) -> Option<(&str, u32)> { scene::interaction::parse_linear(id) }

/// 🪧️ Captures a staged drag and its layout-space target reach.
pub fn staged_distances(tolerance: f64) -> Vec<f64> { vec![-1.0, tolerance] }

/// 📐️ Reads a staged drag's finite, non-negative target reach.
pub fn staged_tolerance(distances: &[f64]) -> Option<f64> {
    match distances { [-1.0, tolerance] if tolerance.is_finite() && *tolerance >= 0.0 => Some(*tolerance), _ => None }
}


#[derive(semio_framework_value::ToValue, semio_framework_value::FromValue)]
enum LinearDragOrigin {
    Vertex { index: u64, length: u64, point: [f64; 2] },
    Target { curve: String },
    Copies { curve: String, rows: Vec<Nest2dLinearElement> },
}

fn selected_elements<'a>(plan: &'a Nest2dLinearSnapshot, keys: &[String]) -> Option<BTreeMap<(&'a str, u32), &'a Nest2dLinearElement>> {
    let selected: BTreeSet<_> = keys.iter().map(|key| linear_key(key)).collect::<Option<_>>()?;
    if selected.is_empty() || selected.len() != keys.len() { return None; }
    let rows: BTreeMap<_, _> = plan.elements.iter().filter_map(|row| {
        let key = (row.part_id.as_str(), row.copy);
        selected.contains(&key).then_some((key, row))
    }).collect();
    (rows.len() == selected.len()).then_some(rows)
}

fn capture_drag_origin(plan: &Nest2dLinearSnapshot, keys: &[String]) -> Option<LinearDragOrigin> {
    if let [key] = keys {
        if key == "linear:target" { return Some(LinearDragOrigin::Target { curve: linear_curve_identity(&plan.curve) }); }
        if let Some(index) = key.strip_prefix("linear:vertex:") {
            let index = index.parse::<usize>().ok()?;
            return Some(LinearDragOrigin::Vertex { index: index as u64, length: plan.curve.len() as u64, point: *plan.curve.get(index)? });
        }
    }
    let rows = selected_elements(plan, keys)?.into_values().cloned().collect();
    Some(LinearDragOrigin::Copies { curve: linear_curve_identity(&plan.curve), rows })
}

/// 🧾️ Captures only the authored geometry that can invalidate this drag.
pub fn linear_base(document: &Nest2dSnapshot, keys: &[String]) -> Vec<String> {
    document.rules.linear.as_ref().and_then(|plan| capture_drag_origin(plan, keys))
        .map(|origin| vec![semio_framework_pack_json::to_json_string(&origin)]).unwrap_or_default()
}

/// ↔️ Translates the target while preserving distance constraints.
pub fn translate_target(plan: &Nest2dLinearSnapshot, delta: [f64; 2]) -> Option<Nest2dLinearSnapshot> {
    if !delta.into_iter().all(f64::is_finite) { return None; }
    let mut next = plan.clone();
    for point in &mut next.curve { point[0] += delta[0]; point[1] += delta[1]; }
    validate_linear(&next).ok()?;
    Some(next)
}

fn copy_distances<'a>(curve: &[[f64; 2]], ids: &'a [String], distances: &[f64], from: [f64; 2], to: [f64; 2]) -> Option<BTreeMap<(&'a str, u32), f64>> {
    if let Some(tolerance) = staged_tolerance(distances) {
        let [id] = ids else { return None };
        let (error, distance) = scene::interaction::linear_nearest(curve, to)?;
        return (error <= tolerance).then_some(BTreeMap::from([(linear_key(id)?, distance)]));
    }
    let &[distance, ..] = distances else { return None };
    if distance < 0.0 || ids.len() != distances.len() { return None; }
    let mut delta = 0.0;
    if from != to {
        let mut offset = 0.0;
        let mut origin = None;
        for run in curve.windows(2) {
            let length = (run[1][0] - run[0][0]).hypot(run[1][1] - run[0][1]);
            if distance <= offset + length {
                let t = (distance - offset) / length;
                origin = Some([run[0][0] + t * (run[1][0] - run[0][0]), run[0][1] + t * (run[1][1] - run[0][1])]);
                break;
            }
            offset += length;
        }
        let origin = origin?;
        let wanted = [origin[0] + to[0] - from[0], origin[1] + to[1] - from[1]];
        delta = scene::interaction::linear_nearest(curve, wanted)?.1 - distance;
    }
    ids.iter().zip(distances).map(|(id, distance)| Some((linear_key(id)?, distance + delta))).collect()
}

/// 📏️ Projects a target or selected copies through a linear drag.
pub fn linear_drag(base: &Nest2dLinearSnapshot, ids: &[String], distances: &[f64], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dLinearSnapshot> {
    let id = ids.first()?;
    if id == "linear:target" {
        return (ids.len() == 1 && distances.is_empty()).then(|| translate_target(base, [to[0] - from[0], to[1] - from[1]])).flatten();
    }
    if let Some(vertex) = id.strip_prefix("linear:vertex:") {
        if !distances.is_empty() || ids.len() != 1 { return None; }
        let index = vertex.parse::<usize>().ok()?;
        base.curve.get(index)?;
        let mut plan = base.clone();
        let point = &mut plan.curve[index];
        let delta = [to[0] - from[0], to[1] - from[1]];
        *point = [point[0] + delta[0], point[1] + delta[1]];
        validate_linear(&plan).ok()?;
        return Some(plan);
    }
    let edits = copy_distances(&base.curve, ids, distances, from, to)?;
    let mut plan = base.clone();
    let mut found = 0;
    for element in &mut plan.elements {
        if let Some(distance) = edits.get(&(element.part_id.as_str(), element.copy)) {
            element.pinned_distance = Some(*distance);
            found += 1;
        }
    }
    if found != ids.len() { return None; }
    validate_linear(&plan).ok()?;
    Some(plan)
}

/// 🛡️ Resolves the still-current portion of a captured gesture.
pub fn linear_drag_base<'a>(document: &'a Nest2dSnapshot, keys: &[String], base: &[String]) -> Option<&'a Nest2dLinearSnapshot> {
    let [encoded] = base else { return None };
    let origin: LinearDragOrigin = semio_framework_pack_json::from_json_str(encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let current = document.rules.linear.as_ref()?;
    let matches = match origin {
        LinearDragOrigin::Vertex { index, length, point } => matches!(keys, [key]
            if key.strip_prefix("linear:vertex:").and_then(|key| key.parse::<u64>().ok()) == Some(index))
            && current.curve.len() as u64 == length && current.curve.get(usize::try_from(index).ok()?) == Some(&point),
        LinearDragOrigin::Target { curve } => matches!(keys, [key] if key == "linear:target") && linear_curve_identity(&current.curve) == curve,
        LinearDragOrigin::Copies { curve, rows } => linear_curve_identity(&current.curve) == curve
            && selected_elements(current, keys)?.into_values().eq(rows.iter()),
    };
    matches.then_some(current)
}
/// 👁️ Recomputes a drag preview against the same captured-source guard as its eventual edit.
pub fn linear_drag_preview(document: &Nest2dSnapshot, keys: &[String], base: &[String], distances: &[f64], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dLinearSnapshot> {
    linear_drag(linear_drag_base(document, keys, base)?, keys, distances, from, to)
}

/// 🧬️ Resolves a valid drag to a guarded edit, or an unchanged pose.
pub fn linear_drag_edit(document: &Nest2dSnapshot, keys: &[String], base: &[String], distances: &[f64], from: [f64; 2], to: [f64; 2]) -> Option<Option<Nest2dMutation>> {
    let current = linear_drag_base(document, keys, base)?;
    if linear_key(keys.first()?).is_some() {
        let projected = copy_distances(&current.curve, keys, distances, from, to)?;
        let mut changes = Vec::with_capacity(projected.len());
        validate_linear_pin_projection(current, |row| {
            let Some(replacement) = projected.get(&(row.part_id.as_str(), row.copy)).copied() else { return row.pinned_distance };
            if row.pinned_distance != Some(replacement) { changes.push(LinearPinChange { expected: row.clone(), replacement: Some(replacement) }); }
            Some(replacement)
        }).ok()?;
        return Some((!changes.is_empty()).then(|| Nest2dMutation::SetLinearPins(SetLinearPins { expected_curve: Some(linear_curve_identity(&current.curve)), changes })));
    }
    let replacement = linear_drag(current, keys, distances, from, to)?;
    if replacement.curve == current.curve { return Some(None); }
    let id = keys.first()?;
    let edit = if id == "linear:target" {
        LinearCurveEdit::Translate { delta: [to[0] - from[0], to[1] - from[1]], corrections: Vec::new() }
    } else {
        let index = id.strip_prefix("linear:vertex:")?.parse::<u32>().ok()?;
        LinearCurveEdit::Vertex { index, replacement: replacement.curve[index as usize] }
    };
    Some(Some(Nest2dMutation::SetLinearCurve(SetLinearCurve { expected_curve: linear_curve_identity(&current.curve), edit })))
}

/// 📥️ Produces only a changed, guarded edit for direct release.
pub fn linear_drag_leaf(document: &Nest2dSnapshot, keys: &[String], base: &[String], distances: &[f64], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dMutation> {
    linear_drag_edit(document, keys, base, distances, from, to).flatten()
}

/// ✋️ Adopts a displayed placement at its press pose when a drag starts on the target.
pub fn linear_drag_begin(document: &Nest2dSnapshot, keys: &[String], base: &[String], distances: &[f64], from: [f64; 2]) -> Option<Nest2dMutation> {
    if staged_tolerance(distances).is_some() { return None; }
    linear_drag_leaf(document, keys, base, distances, from, from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::snapshot::Nest2dRules;

    #[test]
    fn drag_origin_retains_only_the_selected_geometry() {
        let data: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/linear-drag-origin.json")).unwrap();
        let mut plan = Nest2dLinearSnapshot { curve: serde_json::from_value(data["curve"].clone()).unwrap(), ..Default::default() };
        plan.curve.extend((3..data["targetVertices"].as_u64().unwrap()).map(|index| [50.0 + index as f64, 0.0]));
        let (selected, other) = (data["selectedKind"].as_str().unwrap(), data["otherKind"].as_str().unwrap());
        let element = |id: &str, copy| Nest2dLinearElement { part_id: id.into(), copy, start: [0.0, 0.0], end: [2.0, 0.0], pinned_distance: None };
        plan.elements.push(element(selected, 0));
        plan.elements.extend((0..data["otherCopies"].as_u64().unwrap() as u32).map(|copy| element(other, copy)));
        let mut document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan), ..Default::default() }, ..Default::default() };
        let vertex = [format!("linear:vertex:{}", data["selectedVertex"].as_u64().unwrap())];
        let target = ["linear:target".into()];
        let copy = [scene::interaction::linear_id(selected, 0)];
        for (kind, keys) in [("vertex", &vertex), ("target", &target), ("copy", &copy)] {
            let base = linear_base(&document, keys);
            assert!(base[0].len() <= data["maximumBytes"][kind].as_u64().unwrap() as usize);
            assert!(!base[0].contains(other));
            assert!(linear_drag_base(&document, keys, &base).is_some());
        }
        let base = linear_base(&document, &copy);
        document.rules.linear.as_mut().unwrap().elements[1].pinned_distance = Some(8.0);
        assert!(linear_drag_base(&document, &copy, &base).is_some());
        assert!(linear_drag_base(&document, &target, &base).is_none());
        document.rules.linear.as_mut().unwrap().elements[0].pinned_distance = Some(12.0);
        assert!(linear_drag_base(&document, &copy, &base).is_none());
    }

    #[test]
    fn copy_drag_records_only_the_changed_copy() {
        let data: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/linear-drag-origin.json")).unwrap();
        let drag = &data["copyDrag"];
        let point = |name: &str| -> [f64; 2] { serde_json::from_value(drag[name].clone()).unwrap() };
        let (from, to, blocked) = (point("from"), point("to"), point("blockedAt"));
        let selected = data["selectedKind"].as_str().unwrap();
        let other = data["otherKind"].as_str().unwrap();
        let element = |id: &str, copy, pinned_distance| Nest2dLinearElement { part_id: id.into(), copy, start: [0.0, 0.0], end: [2.0, 0.0], pinned_distance };
        let mut plan = Nest2dLinearSnapshot { curve: serde_json::from_value(drag["curve"].clone()).unwrap(), ..Default::default() };
        plan.elements.push(element(selected, 0, Some(from[0])));
        plan.elements.extend((0..data["otherCopies"].as_u64().unwrap() as u32).map(|copy| element(other, copy, (copy == 0).then_some(blocked[0]))));
        let mut document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan), ..Default::default() }, ..Default::default() };
        let keys = [scene::interaction::linear_id(selected, 0)];
        let base = linear_base(&document, &keys);
        let distances = [from[0]];
        assert!(linear_drag_begin(&document, &keys, &base, &distances, from).is_none());
        assert!(matches!(linear_drag_edit(&document, &keys, &base, &distances, from, from), Some(None)));
        assert!(linear_drag_edit(&document, &keys, &base, &distances, from, blocked).is_none());
        let Nest2dMutation::SetLinearPins(edit) = linear_drag_leaf(&document, &keys, &base, &distances, from, to).unwrap() else { panic!("expected a compact linear edit") };
        let encoded = semio_framework_pack_json::to_json_string(&edit);
        assert!(encoded.len() <= drag["maximumBytes"].as_u64().unwrap() as usize);
        assert!(!encoded.contains(other));
        assert_eq!(edit.changes.len(), 1);
        assert_eq!(edit.changes[0].replacement, Some(to[0]));
        let current = document.rules.linear.as_mut().unwrap();
        current.gap = 0.5;
        current.elements[1].pinned_distance = Some(blocked[0] + 4.0);
        let next = edit.plan_after(current).unwrap();
        assert_eq!(next.gap, 0.5);
        assert_eq!(next.elements[1..], current.elements[1..]);
        current.elements[0].pinned_distance = Some(from[0] + 1.0);
        assert!(edit.plan_after(current).is_none());
    }

    #[test]
    fn vertex_drag_keeps_a_peer_edit_to_another_vertex() {
        let plan = Nest2dLinearSnapshot { curve: vec![[0.0, 0.0], [20.0, 10.0], [40.0, 0.0]], ..Default::default() };
        let mut document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan), ..Default::default() }, ..Default::default() };
        let key = ["linear:vertex:1".into()];
        let baseline = linear_base(&document, &key);
        document.rules.linear.as_mut().unwrap().curve[2] = [40.0, 15.0];
        let from = [20.0, 10.0];
        let to = [20.0, 12.0];
        let preview = linear_drag_preview(&document, &key, &baseline, &[], from, to).unwrap();
        assert_eq!(preview.curve, [[0.0, 0.0], to, [40.0, 15.0]]);
        let Nest2dMutation::SetLinearCurve(change) = linear_drag_leaf(&document, &key, &baseline, &[], from, to).unwrap() else { panic!("curve edit") };
        assert_eq!(change.plan_after(document.rules.linear.as_ref().unwrap()), Some(preview));
        assert!(linear_drag_base(&document, &["linear:target".into()], &baseline).is_none());
        document.rules.linear.as_mut().unwrap().curve[1] = [20.0, 11.0];
        assert!(linear_drag_preview(&document, &key, &baseline, &[], from, to).is_none());
    }

    #[test]
    fn staged_drop_uses_pointer_and_rejects_stale_element() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️scene/🧪️tests/🧫️fixtures/linear-staging.json")).unwrap();
        let point = |key| [fixture[key][0].as_f64().unwrap(), fixture[key][1].as_f64().unwrap()];
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [100.0, 0.0]], elements: vec![Nest2dLinearElement { part_id: "beam".into(), copy: 0, start: [0.0, 0.0], end: [2.0, 0.0], pinned_distance: None }], gap: 0.0 };
        let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan), ..Default::default() }, ..Default::default() };
        let keys = vec!["linear:copy:beam#0".into()];
        let base = linear_base(&document, &keys);
        let distances = staged_distances(fixture["tolerance"].as_f64().unwrap());
        let origin = [10.0, -20.0];
        assert!(linear_drag_begin(&document, &keys, &base, &distances, origin).is_none());
        assert!(linear_drag_leaf(&document, &keys, &base, &distances, origin, [50.0, 9.0]).is_none());
        let Nest2dMutation::SetLinearPins(drop) = linear_drag_leaf(&document, &keys, &base, &distances, origin, point("drop")).unwrap() else { panic!("expected a linear edit") };
        assert_eq!(drop.changes[0].replacement, Some(fixture["distance"].as_f64().unwrap()));
        let mut peer = document.clone();
        peer.rules.linear.as_mut().unwrap().gap = 0.5;
        let preview = linear_drag_preview(&peer, &keys, &base, &distances, origin, point("drop")).unwrap();
        let Nest2dMutation::SetLinearPins(change) = linear_drag_leaf(&peer, &keys, &base, &distances, origin, point("drop")).unwrap() else { panic!("expected a linear edit") };
        assert_eq!(Some(preview.clone()), change.plan_after(peer.rules.linear.as_ref().unwrap()));
        assert_eq!(preview.gap, 0.5);
        peer.rules.linear.as_mut().unwrap().elements[0].end[0] = 3.0;
        assert!(linear_drag_preview(&peer, &keys, &base, &distances, origin, point("drop")).is_none());
        assert!(linear_drag_leaf(&peer, &keys, &base, &distances, origin, point("drop")).is_none());
    }
}

/// 📍️ Presents the retained Curve points field in its editable wire syntax.
pub fn curve_points_text(curve: &[[f64; 2]]) -> String {
    curve.iter().map(|point| format!("{},{}", point[0], point[1])).collect::<Vec<_>>().join(";")
}
