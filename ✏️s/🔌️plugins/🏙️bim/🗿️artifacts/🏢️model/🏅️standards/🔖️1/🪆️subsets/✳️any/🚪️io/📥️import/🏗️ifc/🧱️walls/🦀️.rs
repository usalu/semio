//! 🧱️ Walls and their openings. A wall is read from its `Axis` representation, its swept `Body` (height and base level), and its layer set (type and location line); an opening from its void,
//! its filling window or door, and the position of its placement projected onto the host axis.

use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::Doc;
use crate::standards::v1::subsets::any::io::import::ifc::data::{label, number};
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid;
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::{real, text, Section};
use crate::standards::v1::subsets::any::io::import::ifc::spatial::{authoring_of, phase_of, set_of};
use crate::standards::v1::subsets::any::io::import::ifc::Import;
use crate::standards::v1::subsets::any::io::import::ifc::pace;
use semio_s_artifact_bim_model_tests_5::standards::v1::subsets::any::io::export::ifc::walls::{ATTACH_SET, REVEAL_SET};
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::offsets_of;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, DoorLeaves, Layer, LayerFunction, LocationLine, OpeningKind, Point2, Swing, TopConstraint};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{DoorType, Opening, Wall, WallType, WindowType};
use semio_framework_geometry::bulge::BulgeSeg;
use semio_framework_geometry::Point;

fn layers_of(i: &Import<'_>, wall_ifc: u64) -> Option<(Vec<Layer>, Option<(bool, f64)>, String)> {
    let definition = *i.doc.index.materials.get(&wall_ifc)?;
    let (set, usage) = match i.doc.args(definition, "IFCMATERIALLAYERSETUSAGE") {
        Some(usage) => (usage[0].as_ref_id()?, Some((usage[2].as_enum() == Some("NEGATIVE"), real(usage, 3).unwrap_or(0.0)))),
        None => (definition, None),
    };
    let args = i.doc.args(set, "IFCMATERIALLAYERSET")?;
    let layers = args[0]
        .as_list()?
        .iter()
        .filter_map(|layer| i.doc.follow_args(layer, "IFCMATERIALLAYER"))
        .map(|layer| Layer { material: layer[0].as_ref_id().and_then(|material| i.material_ids.get(&material)).cloned().unwrap_or_default(), thickness: real(layer, 1).unwrap_or(0.0), function: LayerFunction::Structure })
        .collect();
    Some((layers, usage, text(args, 1)))
}

fn wall_type_for(i: &mut Import<'_>, wall_ifc: u64, layers: Vec<Layer>, name: &str) -> String {
    if let Some(known) = i.doc.index.types.get(&wall_ifc).and_then(|kind| i.type_ids.get(kind)).filter(|id| i.model.wall_types.contains_key(*id)) {
        return known.clone();
    }
    if let Some((id, _)) = i.model.wall_types.iter().find(|(_, kind)| kind.layers.len() == layers.len() && kind.layers.iter().zip(&layers).all(|(a, b)| a.material == b.material && (a.thickness - b.thickness).abs() < 1e-9)) {
        return id.clone();
    }
    let thickness: f64 = layers.iter().map(|layer| layer.thickness).sum();
    let base = if name.is_empty() { format!("wt-{}", (thickness * 1000.0).round() as i64) } else { format!("wt-{}", Import::slug(name)) };
    let id = Import::unused(&base, |candidate| i.model.wall_types.contains_key(candidate));
    i.model.wall_types.cold_insert(id.clone(), WallType { name: if name.is_empty() { format!("Wall {} mm", (thickness * 1000.0).round() as i64) } else { name.to_string() }, layers });
    id
}

fn location_for(i: &Import<'_>, wall: &Wall, left: f64) -> LocationLine {
    [LocationLine::Center, LocationLine::Interior, LocationLine::Exterior, LocationLine::CoreCenter]
        .into_iter()
        .find(|location| (offsets_of(&i.model, &Wall { location: *location, ..wall.clone() }).left - left).abs() < 1e-6)
        .unwrap_or(LocationLine::Center)
}

fn wall(i: &mut Import<'_>, instance_id: u64, args: &[semio_s_artifact_stdio_contract::part21::Part21Value], entity: &str) {
    let label_text = text(args, 2);
    let Some(storey) = i.storey_of(instance_id) else {
        i.skip(entity, &label_text, "it is not contained in a storey");
        return;
    };
    let id = semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::Doc::identity(args, entity).unwrap_or_else(|| format!("w-{instance_id}"));
    let to_building = i.in_building(&args[5], &storey);
    let body = i.doc.body(args);
    let edge = i.doc.axis_edge(args).or_else(|| match body.as_ref().map(|body| &body.section) {
        Some(Section::Rectangle { width, .. }) => Some(semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::Edge { start: [0.0, 0.0], end: [*width, 0.0], bulge: 0.0 }),
        _ => None,
    });
    let attach = set_of(&i.doc, instance_id, ATTACH_SET);
    let elevation = i.levels.get(&storey).map_or(0.0, |level| level.elevation);
    let swept = body.as_ref().map(|body| (body.depth * body.direction[2].abs(), to_building.point(body.position.origin)[2] - elevation));
    let (Some(edge), Some((height, base_offset))) = (edge, swept.or(number(&attach, "Height").zip(number(&attach, "BaseLevel")))) else {
        i.skip(entity, &label_text, "it has no axis and neither a swept body nor an attach record");
        return;
    };
    let section = body.as_ref().map(|body| &body.section);
    let map = |point: [f64; 2]| {
        let world = to_building.point([point[0], point[1], 0.0]);
        Point2 { x: (world[0] * 1e9).round() / 1e9, y: (world[1] * 1e9).round() / 1e9 }
    };
    let (start, end) = (map(edge.start), map(edge.end));
    let axis = if edge.bulge.abs() < 1e-12 { Axis::Line { start, end } } else { Axis::Arc { start, end, bulge: edge.bulge } };
    let found = layers_of(i, instance_id);
    let (layers, usage, set_name) = found.unwrap_or_else(|| {
        let thickness = match section {
            Some(Section::Rectangle { depth, .. }) => *depth,
            _ => 0.0,
        };
        (vec![Layer { material: String::new(), thickness, function: LayerFunction::Structure }], None, String::new())
    });
    let thickness: f64 = layers.iter().map(|layer| layer.thickness).sum();
    let wall_type = wall_type_for(i, instance_id, layers, &set_name);
    let left = match (usage, section) {
        (Some((negative, offset)), _) => if negative { offset } else { offset + thickness },
        (None, Some(Section::Rectangle { centre, .. })) => centre[1] + thickness / 2.0,
        _ => thickness / 2.0,
    };
    let mut row = Wall { storey, wall_type, axis, location: LocationLine::Center, base_offset, top: TopConstraint::Unconnected { height }, phase: phase_of(&i.doc, instance_id), start_join: None, end_join: None, base_slab: None, name: if label_text == id { String::new() } else { label_text } };
    row.location = location_for(i, &row, left);
    i.model.walls.cold_insert(id.clone(), row);
    i.ids.insert(instance_id, id);
}

fn window_type(i: &mut Import<'_>, fill_ifc: u64, fill: &[semio_s_artifact_stdio_contract::part21::Part21Value], width: f64, height: f64, sill: f64) -> String {
    if let Some(known) = i.doc.index.types.get(&fill_ifc).and_then(|kind| i.type_ids.get(kind)).filter(|id| i.model.window_types.contains_key(*id)) {
        return known.clone();
    }
    let thermal = crate::standards::v1::subsets::any::io::import::ifc::energy::occurrence_thermal(&i.doc, fill_ifc, true);
    let row = WindowType { name: text(fill, 2), width, height, sill, frame_width: 0.05, frame_depth: 0.08, panes: 1, material: String::new(), u_value: thermal.u_value, g_value: thermal.g_value, visible_transmittance: thermal.visible_transmittance, frame_fraction: thermal.frame_fraction };
    if let Some((id, _)) = i.model.window_types.iter().find(|(_, known)| **known == row) {
        return id.clone();
    }
    let id = Import::unused("wnd-imported", |candidate| i.model.window_types.contains_key(candidate));
    i.model.window_types.cold_insert(id.clone(), row);
    id
}

fn door_type(i: &mut Import<'_>, fill_ifc: u64, fill: &[semio_s_artifact_stdio_contract::part21::Part21Value], width: f64, height: f64) -> String {
    if let Some(known) = i.doc.index.types.get(&fill_ifc).and_then(|kind| i.type_ids.get(kind)).filter(|id| i.model.door_types.contains_key(*id)) {
        return known.clone();
    }
    let thermal = crate::standards::v1::subsets::any::io::import::ifc::energy::occurrence_thermal(&i.doc, fill_ifc, false);
    let row = DoorType { name: text(fill, 2), width, height, frame_width: 0.05, frame_depth: 0.1, leaves: DoorLeaves::Single, swing: Swing::Left, material: String::new(), u_value: thermal.u_value };
    if let Some((id, _)) = i.model.door_types.iter().find(|(_, known)| **known == row) {
        return id.clone();
    }
    let id = Import::unused("dr-imported", |candidate| i.model.door_types.contains_key(candidate));
    i.model.door_types.cold_insert(id.clone(), row);
    id
}

fn opening(i: &mut Import<'_>, host_ifc: u64, opening_ifc: u64) {
    let (Some(host), Some(args)) = (i.ids.get(&host_ifc).cloned(), i.doc.args(opening_ifc, "IFCOPENINGELEMENT")) else { return };
    let (axis, storey, base_offset) = if let Some(row) = i.model.walls.get(&host) {
        (row.axis.clone(), row.storey.clone(), row.base_offset)
    } else if let Some(row) = i.model.curtain_walls.get(&host) {
        (row.axis.clone(), row.storey.clone(), row.base_offset)
    } else {
        return;
    };
    let id = semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::Doc::identity(args, "IFCOPENINGELEMENT").unwrap_or_else(|| format!("o-{opening_ifc}"));
    let Some(body) = i.doc.body(args) else {
        i.skip("IFCOPENINGELEMENT", &id, "it has no swept body");
        return;
    };
    let to_building = i.in_building(&args[5], &storey);
    let origin = to_building.point(body.position.origin);
    let width = match body.section {
        Section::Rectangle { width, .. } => width,
        _ => {
            i.skip("IFCOPENINGELEMENT", &id, "its profile is not a rectangle");
            return;
        }
    };
    let height = body.depth * body.direction[2].abs();
    let segment = match &axis {
        Axis::Line { start, end } => BulgeSeg::line(Point::new(start.x, start.y), Point::new(end.x, end.y)),
        Axis::Arc { start, end, bulge } => BulgeSeg::new(Point::new(start.x, start.y), Point::new(end.x, end.y), *bulge),
    };
    let offset = semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::snap(segment.closest(Point::new(origin[0], origin[1])).t * segment.length());
    let base_z = i.levels.get(&storey).map_or(0.0, |level| level.elevation) + base_offset;
    let filler = i.doc.index.filling.get(&opening_ifc).copied();
    let sill = number(&authoring_of(&i.doc, filler.unwrap_or(opening_ifc)), "Sill").unwrap_or(origin[2] - base_z);
    let window = filler.and_then(|fill| i.doc.args(fill, "IFCWINDOW").map(|args| (fill, args)));
    let door = filler.and_then(|fill| i.doc.args(fill, "IFCDOOR").map(|args| (fill, args)));
    let (kind, kind_sill, kind_size) = if let Some((fill, fill_args)) = window {
        let window_id = window_type(i, fill, fill_args, width, height, sill);
        let row = &i.model.window_types[&window_id];
        let (type_sill, size) = (row.sill, (row.width, row.height));
        (OpeningKind::Window { window_type: window_id }, type_sill, Some(size))
    } else if let Some((fill, fill_args)) = door {
        let door_id = door_type(i, fill, fill_args, width, height);
        let row = &i.model.door_types[&door_id];
        let size = (row.width, row.height);
        (OpeningKind::Door { door_type: door_id }, 0.0, Some(size))
    } else {
        (OpeningKind::Void { width, height }, 0.0, None)
    };
    let differs = |own: f64, kind: Option<f64>| kind.filter(|kind| (own - kind).abs() > 1e-9).map(|_| own);
    let sill_override = ((sill - kind_sill).abs() > 1e-9).then_some(sill);
    let flip_facing = filler.and_then(|fill| i.doc.args(fill, if window.is_some() { "IFCWINDOW" } else { "IFCDOOR" })).and_then(|fill| i.doc.follow_args(&fill[5], "IFCLOCALPLACEMENT")).map(|placement| i.doc.axis_placement(&placement[1])).is_some_and(|placement: Rigid| placement.z[1] > 0.0);
    let flip_hand = filler.map(|fill| authoring_of(&i.doc, fill)).is_some_and(|rows| label(&rows, "FlipHand").as_deref() == Some("true"));
    let name = filler.and_then(|fill| i.doc.get(fill)).and_then(|instance| instance.primary()).map(|(_, fill_args)| text(fill_args, 2)).unwrap_or_else(|| text(args, 2));
    let reveal = set_of(&i.doc, opening_ifc, REVEAL_SET);
    let reveal_material = label(&reveal, "RevealMaterial").filter(|material| i.model.materials.contains_key(material));
    i.model.openings.cold_insert(
        id.clone(),
        Opening { host, kind, offset, sill_override, width: differs(width, kind_size.map(|size| size.0)), height: differs(height, kind_size.map(|size| size.1)), flip_hand, flip_facing, reveal_depth: number(&reveal, "RevealDepth"), reveal_material, name: if name == id { String::new() } else { name } },
    );
    i.ids.insert(opening_ifc, id.clone());
    if let Some(fill) = filler {
        i.ids.insert(fill, id);
    }
}

/// 🧱️ Reads every wall, then every opening of those walls.
pub async fn read(i: &mut Import<'_>) {
    let mut walls: std::collections::BTreeMap<_, _> = std::mem::take(&mut i.model.walls).into_entries().collect();
    let mut opened: std::collections::BTreeMap<_, _> = std::mem::take(&mut i.model.openings).into_entries().collect();
    for entity in ["IFCWALLSTANDARDCASE", "IFCWALL"] {
        for (index, (instance, args)) in i.doc.rows(entity).into_iter().enumerate() {
            pace(index).await;
            wall(i, instance.id, args, entity);
            walls.extend(std::mem::take(&mut i.model.walls).into_entries());
        }
    }
    i.model.walls = walls.into_iter().collect();
    let voids: Vec<(u64, Vec<u64>)> = i.doc.index.voids.iter().map(|(host, openings)| (*host, openings.clone())).collect();
    for (index, (host, openings)) in voids.into_iter().enumerate() {
        pace(index).await;
        for opening_ifc in openings {
            opening(i, host, opening_ifc);
            opened.extend(std::mem::take(&mut i.model.openings).into_entries());
        }
    }
    i.model.openings = opened.into_iter().collect();
}

/// 🪟️ Reads openings after their curtain wall hosts have been imported.
pub async fn read_curtain_openings(i: &mut Import<'_>) {
    let mut opened: std::collections::BTreeMap<_, _> = std::mem::take(&mut i.model.openings).into_entries().collect();
    let voids: Vec<(u64, Vec<u64>)> = i.doc.index.voids.iter().filter(|(host, _)| i.ids.get(host).is_some_and(|id| i.model.curtain_walls.contains_key(id))).map(|(host, openings)| (*host, openings.clone())).collect();
    for (index, (host, openings)) in voids.into_iter().enumerate() {
        pace(index).await;
        for opening_ifc in openings {
            opening(i, host, opening_ifc);
            opened.extend(std::mem::take(&mut i.model.openings).into_entries());
        }
    }
    i.model.openings = opened.into_iter().collect();
}
