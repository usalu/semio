//! 📏️ Pure linear gesture projection and guarded edits.

use crate::scene;
use crate::schema::{mutations::Nest2dMutation, snapshot::{validate_linear, Nest2dLinearSnapshot, Nest2dSnapshot}};
use std::collections::BTreeMap;

fn linear_key(id: &str) -> Option<(&str, u32)> { scene::interaction::parse_linear(id) }

/// 🪧️ Captures a staged drag and its layout-space target reach.
pub fn staged_distances(tolerance: f64) -> Vec<f64> { vec![-1.0, tolerance] }

/// 📐️ Reads a staged drag's finite, non-negative target reach.
pub fn staged_tolerance(distances: &[f64]) -> Option<f64> {
    match distances { [-1.0, tolerance] if tolerance.is_finite() && *tolerance >= 0.0 => Some(*tolerance), _ => None }
}


/// 🧾️ Captures the plan at the start of a linear gesture.
pub fn linear_base(document: &Nest2dSnapshot) -> Vec<String> {
    document.rules.linear.as_ref().map(|plan| vec![semio_framework_pack_json::to_json_string(plan)]).unwrap_or_default()
}

/// ↔️ Translates the target while preserving distance constraints.
pub fn translate_target(plan: &Nest2dLinearSnapshot, delta: [f64; 2]) -> Option<Nest2dLinearSnapshot> {
    if !delta.into_iter().all(f64::is_finite) { return None; }
    let mut next = plan.clone();
    for point in &mut next.curve { point[0] += delta[0]; point[1] += delta[1]; }
    validate_linear(&next).ok()?;
    Some(next)
}

/// 📏️ Projects a target or selected copies through a linear drag.
pub fn linear_drag(base: &Nest2dLinearSnapshot, ids: &[String], distances: &[f64], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dLinearSnapshot> {
    let id = ids.first()?;
    if id == "linear:target" {
        return (ids.len() == 1 && distances.is_empty()).then(|| translate_target(base, [to[0] - from[0], to[1] - from[1]])).flatten();
    }
    if distances.first().is_some_and(|distance| *distance < 0.0) && staged_tolerance(distances).is_none() { return None; }
    if let Some(tolerance) = staged_tolerance(distances) {
        if ids.len() != 1 { return None; }
        let key = linear_key(id)?;
        let mut nearest = (f64::INFINITY, 0.0);
        let mut offset = 0.0;
        for run in base.curve.windows(2) {
            let d = [run[1][0] - run[0][0], run[1][1] - run[0][1]];
            let length = d[0].hypot(d[1]);
            if length == 0.0 { return None; }
            let t = (((to[0] - run[0][0]) * d[0] + (to[1] - run[0][1]) * d[1]) / (length * length)).clamp(0.0, 1.0);
            let error = (to[0] - run[0][0] - t * d[0]).hypot(to[1] - run[0][1] - t * d[1]);
            if error < nearest.0 { nearest = (error, offset + t * length); }
            offset += length;
        }
        if nearest.0 > tolerance { return None; }
        let index = base.elements.iter().position(|row| row.part_id == key.0 && row.copy == key.1)?;
        let mut plan = base.clone();
        plan.elements[index].pinned_distance = Some(nearest.1);
        validate_linear(&plan).ok()?;
        return Some(plan);
    }
    if let Some(vertex) = id.strip_prefix("linear:vertex:") {
        let index = vertex.parse::<usize>().ok()?;
        base.curve.get(index)?;
        let mut plan = base.clone();
        let point = &mut plan.curve[index];
        let delta = [to[0] - from[0], to[1] - from[1]];
        *point = [point[0] + delta[0], point[1] + delta[1]];
        validate_linear(&plan).ok()?;
        return Some(plan);
    }
    let &[distance, ..] = distances else { return None };
    if ids.len() != distances.len() { return None; }
    let mut plan = base.clone();
    let mut offset = 0.0;
    let mut origin = None;
    for run in plan.curve.windows(2) {
        let length = (run[1][0] - run[0][0]).hypot(run[1][1] - run[0][1]);
        if distance <= offset + length { let t = (distance - offset) / length; origin = Some([run[0][0] + t * (run[1][0] - run[0][0]), run[0][1] + t * (run[1][1] - run[0][1])]); break; }
        offset += length;
    }
    let origin = origin?;
    let wanted = [origin[0] + to[0] - from[0], origin[1] + to[1] - from[1]];
    let mut best = (f64::INFINITY, 0.0);
    offset = 0.0;
    for run in plan.curve.windows(2) {
        let d = [run[1][0] - run[0][0], run[1][1] - run[0][1]];
        let length = d[0].hypot(d[1]);
        let t = (((wanted[0] - run[0][0]) * d[0] + (wanted[1] - run[0][1]) * d[1]) / (length * length)).clamp(0.0, 1.0);
        let error = (wanted[0] - run[0][0] - t * d[0]).hypot(wanted[1] - run[0][1] - t * d[1]);
        if error < best.0 { best = (error, offset + t * length); }
        offset += length;
    }
    let delta = best.1 - distance;
    let edits: BTreeMap<_, _> = ids.iter().zip(distances).map(|(id, distance)| Some((linear_key(id)?, distance + delta))).collect::<Option<_>>()?;
    let mut changed = 0;
    for element in &mut plan.elements {
        if let Some(distance) = edits.get(&(element.part_id.as_str(), element.copy)) {
            element.pinned_distance = Some(*distance);
            changed += 1;
        }
    }
    if changed != ids.len() { return None; }
    validate_linear(&plan).ok()?;
    Some(plan)
}

/// 🛡️ Resolves the still-current portion of a captured gesture.
pub fn linear_drag_base<'a>(document: &'a Nest2dSnapshot, keys: &[String], base: &[String]) -> Option<&'a Nest2dLinearSnapshot> {
    let [encoded] = base else { return None };
    let original: Nest2dLinearSnapshot = semio_framework_pack_json::from_json_str(encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let current = document.rules.linear.as_ref()?;
    let key = keys.first()?;
    if let Some(vertex) = key.strip_prefix("linear:vertex:") {
        let index = vertex.parse::<usize>().ok()?;
        return (keys.len() == 1 && current.curve.len() == original.curve.len()
            && current.curve.get(index)? == original.curve.get(index)?).then_some(current);
    }
    if original.curve != current.curve { return None; }
    if key == "linear:target" {
        return (keys.len() == 1).then_some(current);
    }
    for id in keys {
        let (part, copy) = linear_key(id)?;
        let old = original.elements.iter().find(|row| row.part_id == part && row.copy == copy)?;
        let now = current.elements.iter().find(|row| row.part_id == part && row.copy == copy)?;
        if old != now { return None; }
    }
    Some(current)
}

/// 👁️ Recomputes a drag preview against the same captured-source guard as its eventual edit.
pub fn linear_drag_preview(document: &Nest2dSnapshot, keys: &[String], base: &[String], distances: &[f64], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dLinearSnapshot> {
    linear_drag(linear_drag_base(document, keys, base)?, keys, distances, from, to)
}

/// 🧬️ Produces the guarded linear edit for a valid drag.
pub fn linear_drag_leaf(document: &Nest2dSnapshot, keys: &[String], base: &[String], distances: &[f64], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dMutation> {
    let current = linear_drag_base(document, keys, base)?;
    let replacement = linear_drag(current, keys, distances, from, to)?;
    Some(Nest2dMutation::ChangeLinear(crate::schema::mutations::change_linear::ChangeLinear { expected: current.clone(), replacement }))
}


/// ✋️ Opens a staged drag without imposing a pin until it reaches the target.
pub fn linear_drag_begin(document: &Nest2dSnapshot, keys: &[String], base: &[String], distances: &[f64], from: [f64; 2]) -> Option<Nest2dMutation> {
    if staged_tolerance(distances).is_some() {
        let current = linear_drag_base(document, keys, base)?;
        return Some(Nest2dMutation::ChangeLinear(crate::schema::mutations::change_linear::ChangeLinear { expected: current.clone(), replacement: current.clone() }));
    }
    linear_drag_leaf(document, keys, base, distances, from, from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::snapshot::{Nest2dLinearElement, Nest2dRules};

    #[test]
    fn vertex_drag_keeps_a_peer_edit_to_another_vertex() {
        let plan = Nest2dLinearSnapshot { curve: vec![[0.0, 0.0], [20.0, 10.0], [40.0, 0.0]], ..Default::default() };
        let mut document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan), ..Default::default() }, ..Default::default() };
        let baseline = linear_base(&document);
        document.rules.linear.as_mut().unwrap().curve[2] = [40.0, 15.0];
        let key = ["linear:vertex:1".into()];
        let from = [20.0, 10.0];
        let to = [20.0, 12.0];
        let preview = linear_drag_preview(&document, &key, &baseline, &[], from, to).unwrap();
        assert_eq!(preview.curve, [[0.0, 0.0], to, [40.0, 15.0]]);
        let Nest2dMutation::ChangeLinear(change) = linear_drag_leaf(&document, &key, &baseline, &[], from, to).unwrap() else { panic!("curve edit") };
        assert_eq!(&change.expected, document.rules.linear.as_ref().unwrap());
        assert_eq!(change.replacement, preview);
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
        let base = linear_base(&document);
        let distances = staged_distances(fixture["tolerance"].as_f64().unwrap());
        let origin = [10.0, -20.0];
        let Nest2dMutation::ChangeLinear(start) = linear_drag_begin(&document, &keys, &base, &distances, origin).unwrap() else { panic!("expected a linear edit") };
        assert_eq!(start.expected, start.replacement);
        assert!(linear_drag_leaf(&document, &keys, &base, &distances, origin, [50.0, 9.0]).is_none());
        let Nest2dMutation::ChangeLinear(drop) = linear_drag_leaf(&document, &keys, &base, &distances, origin, point("drop")).unwrap() else { panic!("expected a linear edit") };
        assert_eq!(drop.replacement.elements[0].pinned_distance, Some(fixture["distance"].as_f64().unwrap()));
        let mut peer = document.clone();
        peer.rules.linear.as_mut().unwrap().gap = 0.5;
        let preview = linear_drag_preview(&peer, &keys, &base, &distances, origin, point("drop")).unwrap();
        let Nest2dMutation::ChangeLinear(change) = linear_drag_leaf(&peer, &keys, &base, &distances, origin, point("drop")).unwrap() else { panic!("expected a linear edit") };
        assert_eq!(preview, change.replacement);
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
