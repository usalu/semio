//! 👻️ Overlay previews: what the next click of a drawing tool creates and what a pending edit makes of the objects.

use crate::editor::dwg_ac1024::interaction::{self, tangent_bulge};
use crate::editor::dwg_ac1024::modes::edit::windows::main::Overlay;
use crate::editor::dwg_ac1024::session::DwgSession;
use crate::editor::dwg_ac1024::shapes;
use semio_s_artifact_stdio_dwg_edits::geometry::{circle_through, Piece};
use semio_s_artifact_stdio_dwg_edits::{chamfer_entities, extend_entity, fillet_entities, move_grip, offset_entity, trim_entity, DwgEdit, DwgEditGrip};
use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation;
use semio_s_artifact_stdio_dwg_scene::{DwgGripKind, DwgScene};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use std::f64::consts::TAU;

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn angle(from: [f64; 2], to: [f64; 2]) -> f64 {
    (to[1] - from[1]).atan2(to[0] - from[0])
}

/// 🖊️ Draws the shape the armed tool is about to create where the plain rubber band would be wrong; `false` for the rest.
pub fn tool(overlay: &mut Overlay<'_>, session: &DwgSession, cursor: [f64; 2]) -> bool {
    let points = &session.points;
    let Some(&first) = points.first() else { return false };
    match (session.tool(), points.len()) {
        ("polyline", count) => {
            let mut pieces: Vec<Piece> = (1..count).map(|at| Piece { a: points[at - 1], b: points[at], bulge: session.bulges.get(at - 1).copied().unwrap_or(0.0), width: [0.0; 2] }).collect();
            let bulge = if session.arc { tangent_bulge(points, &session.bulges, cursor).unwrap_or(0.0) } else { 0.0 };
            pieces.push(Piece { a: points[count - 1], b: cursor, bulge, width: [0.0; 2] });
            overlay.stroke(&shapes::segments(&pieces, false), "accent", 1.0, false, None);
        }
        ("circle", 1) if session.options.circle_mode == "2p" => overlay.arc([(first[0] + cursor[0]) / 2.0, (first[1] + cursor[1]) / 2.0], distance(first, cursor) / 2.0, 0.0, TAU),
        ("circle", 2) if session.options.circle_mode == "3p" => match circle_through(first, points[1], cursor) {
            Some((center, radius)) => overlay.arc(center, radius, 0.0, TAU),
            None => overlay.line(&[first, points[1], cursor], false, "accent", true),
        },
        ("circle", _) if session.options.circle_mode != "" => return true,
        ("arc", 2) if session.options.arc_mode == "sce" => {
            let (center, start) = (points[1], angle(points[1], first));
            overlay.arc(center, distance(center, first), start, semio_s_artifact_stdio_dwg_edits::geometry::sweep(start, angle(center, cursor)));
            overlay.line(&[center, cursor], false, "muted", true);
        }
        ("ellipse", count) if count >= 2 => {
            let major = [points[1][0] - first[0], points[1][1] - first[1]];
            let length = major[0].hypot(major[1]).max(1e-12);
            let third = points.get(2).copied().unwrap_or(cursor);
            let ratio = ((major[0] * (third[1] - first[1]) - major[1] * (third[0] - first[0])).abs() / length / length).min(1.0);
            let ring: Vec<[f64; 2]> = (0..64).map(|step| { let (sin, cos) = (TAU * f64::from(step) / 64.0).sin_cos(); [first[0] + major[0] * cos - major[1] * ratio * sin, first[1] + major[1] * cos + major[0] * ratio * sin] }).collect();
            overlay.line(&ring, true, "accent", count >= 3);
            overlay.line(&[first, cursor], false, "muted", true);
        }
        _ => return false,
    }
    true
}

fn pending(snapshot: &DwgSnapshot, scene: &DwgScene, session: &DwgSession, selection: &[u64], cursor: [f64; 2]) -> Option<DwgEdit> {
    let (drawing, header) = (&snapshot.drawing, &snapshot.header);
    let hover = Some(session.hover).filter(|&handle| handle != 0);
    let first = selection.first().copied();
    match session.tool() {
        "select" if session.grip_object != 0 => {
            let grip = scene.grips(session.grip_object).get(session.grip_index as usize).map(|grip| match grip.kind {
                DwgGripKind::Vertex(at) => DwgEditGrip::Vertex(at),
                DwgGripKind::Midpoint(at) => DwgEditGrip::Midpoint(at),
                DwgGripKind::Center => DwgEditGrip::Center,
                DwgGripKind::Quadrant(at) => DwgEditGrip::Quadrant(at),
                DwgGripKind::Insertion => DwgEditGrip::Insertion,
                DwgGripKind::Control(at) => DwgEditGrip::Control(at),
                DwgGripKind::Node => DwgEditGrip::Node,
            })?;
            move_grip(drawing, header, session.grip_object, grip, cursor).ok()
        }
        "trim" | "extend" => {
            let target = hover?;
            let others: Vec<u64> = selection.iter().copied().filter(|&handle| handle != target).collect();
            if session.tool() == "trim" { trim_entity(drawing, header, target, &others, cursor).ok() } else { extend_entity(drawing, header, target, &others, cursor).ok() }
        }
        "offset" if !session.points.is_empty() => offset_entity(drawing, header, first?, session.options.distance, cursor).ok(),
        "fillet" if !session.points.is_empty() => fillet_entities(drawing, header, first?, session.points[0], hover?, cursor, session.options.radius).ok(),
        "chamfer" if !session.points.is_empty() => {
            let second = if session.options.distance2 > 0.0 { session.options.distance2 } else { session.options.distance };
            chamfer_entities(drawing, header, first?, session.points[0], hover?, cursor, session.options.distance, second).ok()
        }
        _ => None,
    }
}

/// ✂️ Draws the objects as the pending grip drag, trim, extend, offset, fillet or chamfer would leave them.
pub fn edits(overlay: &mut Overlay<'_>, snapshot: &DwgSnapshot, scene: &DwgScene, session: &DwgSession, selection: &[u64]) {
    let Some(cursor) = session.cursor else { return };
    let Some(edit) = pending(snapshot, scene, session, selection, cursor) else { return };
    for mutation in &edit.mutations {
        let DwgMutation::EditObjects(change) = mutation else { continue };
        for put in &change.put {
            let Some(DwgLogicalObjectBody::Entity(body)) = put.object.body.as_ref() else { continue };
            if let Some(outline) = shapes::outline(body) { overlay.stroke(&outline.segments(), "warning", 1.5, false, None); }
        }
    }
}

/// 🪧️ The extra flags of the canvas head record: pan by dragging and a secondary button that belongs to the running tool.
pub fn flags(session: &DwgSession) -> String {
    let mut out = String::new();
    if session.tool() == "pan" { out.push_str(",\"leftDragPans\":true"); }
    if interaction::busy(session) { out.push_str(",\"secondaryGesture\":true"); }
    out
}
