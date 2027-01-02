use super::*;
use crate::model::Model;

fn quad(id: u32, class: SurfaceClass) -> Surface {
    Surface {
        id: EntityId(id),
        name: format!("Surface {id}"),
        zone_id: EntityId(1),
        class,
        vertices_m: vec![[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 2.5], [0.0, 0.0, 2.5]],
        construction_id: EntityId(1),
        outside_boundary_condition: crate::model::OutsideBoundary::OutdoorAir,
        sun_exposed: true,
        wind_exposed: true,
        multiplier: 1,
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// 🪟️ A window carrying nothing but its own authored polygon — every scalar zeroed, so a rendered
/// polygon can only have come from `vertices_m`.
fn authored_window(id: u32, host: u32, vertices_m: Vec<[f64; 3]>) -> Fenestration {
    Fenestration {
        id: EntityId(id),
        name: format!("Window {id}"),
        surface_id: EntityId(host),
        u_value_w_m2k: 3.0,
        shgc: 0.7,
        vlt: 0.8,
        area_m2: 0.0,
        height_m: 0.0,
        sill_height_m: 0.0,
        frame_conductance_w_k: 0.0,
        divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0,
        overhang_offset_m: 0.0,
        fin_depth_m: 0.0,
        fin_offset_m: 0.0,
        glazing_construction_id: None,
        vertices_m,
    }
}

/// 📦️ The six CCW-from-outside faces of an axis-aligned box, all in one zone — the shape every
/// authored example's zone actually has.
fn box_zone_surfaces(zone: u32, first_id: u32, size: [f64; 3]) -> Vec<Surface> {
    let [x, y, z] = size;
    let faces = [
        (SurfaceClass::Floor, vec![[0.0, 0.0, 0.0], [0.0, y, 0.0], [x, y, 0.0], [x, 0.0, 0.0]]),
        (SurfaceClass::Roof, vec![[0.0, 0.0, z], [x, 0.0, z], [x, y, z], [0.0, y, z]]),
        (SurfaceClass::ExteriorWall, vec![[0.0, 0.0, 0.0], [x, 0.0, 0.0], [x, 0.0, z], [0.0, 0.0, z]]),
        (SurfaceClass::ExteriorWall, vec![[x, 0.0, 0.0], [x, y, 0.0], [x, y, z], [x, 0.0, z]]),
        (SurfaceClass::ExteriorWall, vec![[x, y, 0.0], [0.0, y, 0.0], [0.0, y, z], [x, y, z]]),
        (SurfaceClass::ExteriorWall, vec![[0.0, y, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, z], [0.0, y, z]]),
    ];
    faces
        .into_iter()
        .enumerate()
        .map(|(offset, (class, vertices_m))| Surface {
            id: EntityId(first_id + offset as u32),
            name: format!("Face {offset}"),
            zone_id: EntityId(zone),
            class,
            vertices_m,
            construction_id: EntityId(1),
            outside_boundary_condition: crate::model::OutsideBoundary::OutdoorAir,
            sun_exposed: true,
            wind_exposed: true,
            multiplier: 1,
        })
        .collect()
}

fn zone(id: u32, name: &str) -> crate::model::Zone {
    crate::model::Zone { id: EntityId(id), name: name.into(), volume_m3: 0.0, multiplier: 1, conditioned: true, part_of_total_floor_area: true }
}

fn parsed(json: &str) -> Value {
    serde_json::from_str(json).expect("the scene payload is json")
}

#[test]
fn a_quad_fan_triangulates_into_two_triangles() {
    let law: Value = serde_json::from_str(include_str!("🔣️mesh-color.json")).expect("mesh color fixture");
    let mut model = Model { surfaces: vec![quad(7, SurfaceClass::ExteriorWall)], ..Model::default() };
    model.name = "quad".into();
    model.surfaces[0].vertices_m = serde_json::from_value(law["polygon"].clone()).unwrap();
    let rgb: [f64; 3] = serde_json::from_value(law["rgb"].clone()).unwrap();
    let overlay = HashMap::from([(7_u32, rgb)]);
    let (meshes_json, _) = energy_model_scene_parts(&model, &EnergySceneStyle { overlay: Some(&overlay), ..EnergySceneStyle::default() });
    let meshes = parsed(&meshes_json);
    let data = &meshes[0]["data"];
    assert_eq!(data["indices"].as_array().expect("indices").len(), 6, "a quad is exactly two triangles: {meshes_json}");
    assert_eq!(data["positions"].as_array().expect("positions").len(), 18, "three corners per triangle, three floats per corner");
    let colors = data["colors"].as_array().expect("colors");
    let rgba = law["rgba"].as_array().unwrap();
    assert_eq!(colors.len(), law["vertexCount"].as_u64().unwrap() as usize * rgba.len());
    assert!(colors.chunks_exact(rgba.len()).all(|sample| sample.iter().zip(rgba).all(|(actual, expected)| actual.as_f64() == expected.as_f64())));
    assert_eq!(data["normals"].as_array().expect("normals").len(), 18, "one flat normal per emitted corner");
}

#[test]
fn every_instance_id_is_the_raw_entity_id() {
    let model = Model { surfaces: vec![quad(12, SurfaceClass::Roof)], ..Model::default() };
    let (_, instances_json) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let instances = parsed(&instances_json);
    assert_eq!(instances[0]["id"].as_str(), Some("12"), "the instance id is the pick vocabulary: {instances_json}");
    assert_eq!(instances[0]["meshId"].as_str(), Some("energy-surface-12"));
    assert_eq!(instances[0]["objectKind"].as_str(), Some(ENERGY_SCENE_OBJECT_KIND_SURFACE));
    assert_eq!(energy_scene_target_id(EntityId(12)), "12");
}

#[test]
fn a_degenerate_surface_is_skipped_rather_than_faulting() {
    let mut surface = quad(3, SurfaceClass::Floor);
    surface.vertices_m = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let model = Model { surfaces: vec![surface], ..Model::default() };
    let (meshes_json, instances_json) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    assert_eq!(meshes_json, "[]");
    assert_eq!(instances_json, "[]");
}

#[test]
fn a_window_polygon_lies_on_its_host_plane_offset_by_the_lift() {
    let host = quad(1, SurfaceClass::ExteriorWall);
    let window = Fenestration {
        id: EntityId(2),
        name: "Window".into(),
        surface_id: EntityId(1),
        u_value_w_m2k: 3.0,
        shgc: 0.7,
        vlt: 0.8,
        area_m2: 2.0,
        height_m: 1.0,
        sill_height_m: 0.5,
        frame_conductance_w_k: 0.0,
        divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0,
        overhang_offset_m: 0.0,
        fin_depth_m: 0.0,
        fin_offset_m: 0.0,
        glazing_construction_id: None,
        vertices_m: Vec::new(),
    };
    let polygon = fenestration_polygon(&host, &window, 0, 1).expect("a rectangular aperture");
    let normal = normalized(crate::geometry::polygon_normal(&host.vertices_m)).expect("a host normal");
    let origin = host.vertices_m[0];
    for corner in &polygon {
        let distance = dot(sub(*corner, origin), normal);
        assert!((distance - ENERGY_SCENE_WINDOW_OFFSET_M).abs() < 1e-9, "corner {corner:?} is {distance} off the host plane, expected the 5 mm lift");
    }
    let width = dot(sub(polygon[1], polygon[0]), sub(polygon[1], polygon[0])).sqrt();
    let height = dot(sub(polygon[3], polygon[0]), sub(polygon[3], polygon[0])).sqrt();
    assert!((width - 2.0).abs() < 1e-9, "area / height is the width: {width}");
    assert!((height - 1.0).abs() < 1e-9, "the stated height is the height: {height}");
}

#[test]
fn selection_and_hover_publish_instance_flags_and_an_overlay_replaces_the_class_swatch() {
    let model = Model { surfaces: vec![quad(5, SurfaceClass::ExteriorWall)], ..Model::default() };
    let plain = EnergySceneStyle::default();
    let (base_json, _) = energy_model_scene_parts(&model, &plain);

    let selected_ids = vec!["5".to_string()];
    let (selected_json, selected_instances) = energy_model_scene_parts(&model, &EnergySceneStyle { selected_ids: &selected_ids, ..EnergySceneStyle::default() });
    assert_eq!(base_json, selected_json, "selection paint is host-owned");
    assert_eq!(parsed(&selected_instances)[0]["selected"].as_bool(), Some(true));

    let hovered_ids = vec!["5".to_string()];
    let (hovered_json, hovered_instances) = energy_model_scene_parts(&model, &EnergySceneStyle { hovered_ids: &hovered_ids, ..EnergySceneStyle::default() });
    assert_eq!(base_json, hovered_json, "hover paint is host-owned");
    assert_eq!(parsed(&hovered_instances)[0]["hovered"].as_bool(), Some(true));

    let overlay = HashMap::from([(5_u32, [1.0, 0.0, 0.0])]);
    let (overlay_json, _) = energy_model_scene_parts(&model, &EnergySceneStyle { overlay: Some(&overlay), ..EnergySceneStyle::default() });
    let colors = parsed(&overlay_json)[0]["data"]["colors"].as_array().expect("colors").clone();
    assert_eq!(colors[0].as_f64(), Some(1.0), "the overlay replaces the base colour: {overlay_json}");
    assert_eq!(colors[1].as_f64(), Some(0.0));
    assert_eq!(colors[2].as_f64(), Some(0.0));
    assert_eq!(colors[3].as_f64(), Some(1.0));
}

#[test]
fn the_fit_revision_follows_the_geometry_and_the_empty_model_renders() {
    let empty = Model::default();
    let (meshes_json, instances_json) = energy_model_scene_parts(&empty, &EnergySceneStyle::default());
    assert_eq!(meshes_json, "[]");
    assert_eq!(instances_json, "[]");
    assert_eq!(energy_model_extent(&empty), 1.0);
    assert!(energy_model_bounds(&empty).is_none());

    let one = Model { surfaces: vec![quad(1, SurfaceClass::ExteriorWall)], ..Model::default() };
    let two = Model { surfaces: vec![quad(1, SurfaceClass::ExteriorWall), quad(2, SurfaceClass::Roof)], ..Model::default() };
    assert_eq!(energy_model_fit_revision(&one), energy_model_fit_revision(&one), "the revision is deterministic");
    assert_ne!(energy_model_fit_revision(&one), energy_model_fit_revision(&two), "new geometry re-frames the camera");
}

#[test]
fn every_surface_class_and_family_carries_its_own_swatch() {
    let classes = [
        SurfaceClass::ExteriorWall,
        SurfaceClass::InteriorWall,
        SurfaceClass::Roof,
        SurfaceClass::Ceiling,
        SurfaceClass::Floor,
        SurfaceClass::Interzone,
        SurfaceClass::Adiabatic,
        SurfaceClass::Ground,
    ];
    let mut seen: Vec<[f64; 3]> = Vec::new();
    for class in classes {
        let color = surface_class_color(class);
        assert!(color.iter().all(|channel| (0.0..=1.0).contains(channel)), "{class:?} is outside the unit cube");
        assert!(!seen.contains(&color), "{class:?} repeats another class's swatch");
        seen.push(color);
    }
    assert!(!seen.contains(&ENERGY_SCENE_FENESTRATION_COLOR), "glazing must not reuse an opaque class swatch");
    assert!(!seen.contains(&ENERGY_SCENE_SHADING_COLOR), "shading must not reuse an opaque class swatch");
}

#[test]
fn the_bestest_600_example_renders_every_surface_and_every_window() {
    let model = crate::bestest::model("600").expect("ANSI/ASHRAE 140 §5.2 case 600 is registered");
    let (meshes_json, instances_json) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let instances = parsed(&instances_json);
    let ids: Vec<&str> = instances.as_array().expect("instances").iter().filter_map(|entry| entry["id"].as_str()).collect();
    assert_eq!(ids.len(), model.surfaces.len() + model.fenestrations.len() + model.zones.len(), "one instance per surface, per window and per zone volume: {instances_json}");
    for zone in &model.zones {
        assert!(ids.contains(&energy_scene_target_id(zone.id).as_str()), "zone {} draws no volume", zone.id.0);
    }
    for surface in &model.surfaces {
        assert!(ids.contains(&energy_scene_target_id(surface.id).as_str()), "surface {} is missing", surface.id.0);
    }
    for window in &model.fenestrations {
        assert!(ids.contains(&energy_scene_target_id(window.id).as_str()), "window {} is missing", window.id.0);
    }
    assert!(meshes_json.contains(ENERGY_SCENE_FENESTRATION_MESH_PREFIX), "the two south windows carry their own meshes");
    for mesh in parsed(&meshes_json).as_array().expect("meshes") {
        let data = &mesh["data"];
        let vertices = data["positions"].as_array().expect("positions").len() / 3;
        let colors = data["colors"].as_array().expect("colors");
        assert_eq!(colors.len(), vertices * 4, "one RGBA colour at every vertex of {}", mesh["id"]);
        assert!(colors.chunks_exact(4).all(|rgba| rgba[3].as_f64() == Some(1.0)));
    }
}

//#region 🧱️ZoneVolumes
#[test]
fn a_zone_of_six_box_faces_draws_one_closed_translucent_unpickable_hull() {
    let model = Model { zones: vec![zone(1, "Living")], surfaces: box_zone_surfaces(1, 40, [4.0, 3.0, 2.5]), ..Model::default() };
    let (meshes_json, instances_json) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let instances = parsed(&instances_json);
    let rows = instances.as_array().expect("instances");
    assert_eq!(rows.len(), 7, "six faces plus exactly one zone volume: {instances_json}");

    let volume = rows.last().expect("the zone volume is published last");
    assert_eq!(volume["id"].as_str(), Some("1"), "the zone instance id is the raw entity id the tree addresses");
    assert_eq!(volume["label"].as_str(), Some("Living"), "the zone volume is labelled by its zone");
    assert_eq!(volume["objectKind"].as_str(), Some(ENERGY_SCENE_OBJECT_KIND_ZONE));
    assert_eq!(volume["meshId"].as_str(), Some("energy-zone-1"));
    assert_eq!(volume["disabled"].as_bool(), Some(true), "a zone volume must never occlude the pick of a wall: {instances_json}");
    for row in &rows[..6] {
        assert!(row["disabled"].as_bool().is_none(), "an envelope surface stays pickable: {row}");
    }

    let meshes = parsed(&meshes_json);
    let hull = meshes.as_array().expect("meshes").last().expect("the zone mesh").clone();
    assert_eq!(hull["id"].as_str(), Some("energy-zone-1"));
    let indices = hull["data"]["indices"].as_array().expect("indices").len();
    assert_eq!(indices, 36, "a box hull is 12 triangles: {hull}");
    let colors = hull["data"]["colors"].as_array().expect("colors");
    assert_eq!(colors.len(), indices * 4, "one RGBA colour per emitted corner");
    assert_eq!(colors[0].as_f64(), Some(ENERGY_SCENE_ZONE_COLOR[0]), "the zone swatch is its own");
}

#[test]
fn the_box_hull_encloses_exactly_the_zone_volume_the_engine_integrates() {
    let model = Model { zones: vec![zone(1, "Living")], surfaces: box_zone_surfaces(1, 40, [4.0, 3.0, 2.5]), ..Model::default() };
    let triangles = convex_hull_triangles(&zone_hull_points(&model, EntityId(1))).expect("a box encloses a volume");
    let drawn = triangles
        .iter()
        .map(|triangle| {
            let normal = cross3(sub3(triangle[1], triangle[0]), sub3(triangle[2], triangle[0]));
            dot(triangle[0], normal) / 6.0
        })
        .sum::<f64>()
        .abs();
    let faces: Vec<&[[f64; 3]]> = model.surfaces.iter().map(|surface| surface.vertices_m.as_slice()).collect();
    let integrated = crate::geometry::zone_volume_from_surfaces(&faces);
    assert!((drawn - 30.0).abs() < 1e-9, "4 × 3 × 2.5 m is 30 m³, drawn {drawn}");
    assert!((drawn - integrated).abs() < 1e-9, "the drawn hull and the engine's volume must agree: {drawn} vs {integrated}");
}

#[test]
fn an_empty_or_flat_zone_draws_no_volume_at_all() {
    let empty = Model { zones: vec![zone(9, "Plenum")], ..Model::default() };
    let (meshes_json, instances_json) = energy_model_scene_parts(&empty, &EnergySceneStyle::default());
    assert_eq!(meshes_json, "[]", "a zone with no member surface has no shape to draw");
    assert_eq!(instances_json, "[]");
    assert!(zone_hull_points(&empty, EntityId(9)).is_empty());

    let mut flat = Model { zones: vec![zone(9, "Slab")], surfaces: vec![quad(40, SurfaceClass::Floor)], ..Model::default() };
    flat.surfaces[0].zone_id = EntityId(9);
    let (_, flat_instances) = energy_model_scene_parts(&flat, &EnergySceneStyle::default());
    let flat_rows = parsed(&flat_instances);
    let ids: Vec<&str> = flat_rows.as_array().expect("instances").iter().filter_map(|row| row["id"].as_str()).collect();
    assert_eq!(ids, vec!["40"], "the floor renders, the flat zone does not: {flat_instances}");
    assert!(convex_hull_triangles(&zone_hull_points(&flat, EntityId(9))).is_none());
}

#[test]
fn the_hull_refuses_degenerate_clouds_and_survives_interior_and_duplicate_points() {
    assert!(convex_hull_triangles(&[]).is_none(), "nothing has no hull");
    assert!(convex_hull_triangles(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]]).is_none(), "collinear points enclose nothing");
    assert!(convex_hull_triangles(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]).is_none(), "coplanar points enclose nothing");
    assert!(convex_hull_triangles(&[[0.0, 0.0, f64::NAN], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).is_none(), "a non-finite corner is refused, never rendered");

    let mut cloud: Vec<[f64; 3]> = Vec::new();
    for corner in 0..8 {
        let point = [f64::from(corner & 1), f64::from((corner >> 1) & 1), f64::from((corner >> 2) & 1)];
        cloud.push(point);
        cloud.push(point);
    }
    cloud.push([0.5, 0.5, 0.5]);
    let triangles = convex_hull_triangles(&cloud).expect("a cube has a hull");
    assert_eq!(triangles.len(), 12, "a cube's hull is 12 triangles whatever the input order");
    for triangle in &triangles {
        let normal = cross3(sub3(triangle[1], triangle[0]), sub3(triangle[2], triangle[0]));
        assert!(dot(normal, sub3([0.5, 0.5, 0.5], triangle[0])) < 0.0, "every hull face winds outward: {triangle:?}");
    }
}

#[test]
fn a_selected_zone_volume_still_publishes_the_selected_flag() {
    let model = Model { zones: vec![zone(1, "Living")], surfaces: box_zone_surfaces(1, 40, [4.0, 3.0, 2.5]), ..Model::default() };
    let (plain, _) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let picked = vec!["1".to_string()];
    let (selected, selected_instances) = energy_model_scene_parts(&model, &EnergySceneStyle { selected_ids: &picked, ..EnergySceneStyle::default() });
    assert_eq!(plain, selected, "zone hull vertex colours stay on the violet swatch; disabled style keeps them visible");
    let rows = parsed(&selected_instances);
    assert_eq!(rows.as_array().expect("instances").last().expect("the zone")["selected"].as_bool(), Some(true));
}
//#endregion 🧱️ZoneVolumes

//#region 🧱️AuthoredPolygons
#[test]
fn an_authored_five_vertex_window_renders_as_authored() {
    let host = quad(1, SurfaceClass::ExteriorWall);
    let authored = vec![[1.0, 0.0, 0.5], [3.0, 0.0, 0.5], [3.0, 0.0, 1.6], [2.0, 0.0, 2.1], [1.0, 0.0, 1.6]];
    let model = Model { surfaces: vec![host], fenestrations: vec![authored_window(50, 1, authored.clone())], ..Model::default() };

    let polygon = model_fenestration_polygon(&model, &model.fenestrations[0]).expect("an authored aperture");
    assert_eq!(polygon.len(), 5, "an authored polygon is rendered as authored, never re-derived: {polygon:?}");
    let normal = normalized(crate::geometry::polygon_normal(&model.surfaces[0].vertices_m)).expect("a host normal");
    for (rendered, corner) in polygon.iter().zip(authored.iter()) {
        let offset = sub(*rendered, *corner);
        assert!((dot(offset, normal) - ENERGY_SCENE_WINDOW_OFFSET_M).abs() < 1e-9, "corner {rendered:?} is not the authored corner {corner:?} lifted 5 mm");
        assert!((dot(offset, offset).sqrt() - ENERGY_SCENE_WINDOW_OFFSET_M).abs() < 1e-9, "the lift is the ONLY motion applied to an authored corner");
    }

    let (meshes_json, instances_json) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let window_mesh = parsed(&meshes_json).as_array().expect("meshes").iter().find(|mesh| mesh["id"].as_str() == Some("energy-window-50")).expect("the window mesh").clone();
    assert_eq!(window_mesh["data"]["indices"].as_array().expect("indices").len(), 9, "a five-gon fans into three triangles: {window_mesh}");
    assert_eq!(window_mesh["data"]["positions"].as_array().expect("positions").len(), 27, "three corners per triangle, three floats per corner");
    let rows = parsed(&instances_json);
    let ids: Vec<&str> = rows.as_array().expect("instances").iter().filter_map(|row| row["id"].as_str()).collect();
    assert!(ids.contains(&"50"), "the authored window is one pickable instance: {instances_json}");
}

#[test]
fn an_authored_polygon_wins_over_the_area_height_sill_rectangle() {
    let host = quad(1, SurfaceClass::ExteriorWall);
    let mut derived = authored_window(50, 1, Vec::new());
    derived.area_m2 = 2.0;
    derived.height_m = 1.0;
    derived.sill_height_m = 0.5;
    let mut authored = derived.clone();
    authored.vertices_m = vec![[1.0, 0.0, 0.5], [3.0, 0.0, 0.5], [3.0, 0.0, 1.6], [2.0, 0.0, 2.1], [1.0, 0.0, 1.6]];

    let derived_model = Model { surfaces: vec![host.clone()], fenestrations: vec![derived.clone()], ..Model::default() };
    let authored_model = Model { surfaces: vec![host], fenestrations: vec![authored.clone()], ..Model::default() };
    let rectangle = model_fenestration_polygon(&derived_model, &derived).expect("a derived aperture");
    let polygon = model_fenestration_polygon(&authored_model, &authored).expect("an authored aperture");
    assert_eq!(rectangle.len(), 4, "the same scalars alone still derive the bay rectangle");
    assert_eq!(polygon.len(), 5, "adding `vertices_m` replaces that rectangle rather than being ignored");
}
//#endregion 🧱️AuthoredPolygons

//#region 🧱️InteractionFlags
#[test]
fn hover_and_selection_publish_per_instance_flags_for_every_family() {
    let model = Model { zones: vec![zone(1, "Living")], surfaces: box_zone_surfaces(1, 40, [4.0, 3.0, 2.5]), fenestrations: vec![authored_window(50, 42, vec![[1.0, 0.0, 0.5], [3.0, 0.0, 0.5], [3.0, 0.0, 1.6], [1.0, 0.0, 1.6]])], ..Model::default() };
    for target in ["40", "50", "1"] {
        let ids = vec![target.to_string()];
        let (plain, _) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
        let (hovered_json, instances) = energy_model_scene_parts(&model, &EnergySceneStyle { hovered_ids: &ids, ..EnergySceneStyle::default() });
        let (selected_json, _) = energy_model_scene_parts(&model, &EnergySceneStyle { selected_ids: &ids, ..EnergySceneStyle::default() });
        assert_eq!(plain, hovered_json, "hover paint is host-owned for {target}");
        assert_eq!(plain, selected_json, "selection paint is host-owned for {target}");
        let rows = parsed(&instances);
        let row = rows.as_array().expect("instances").iter().find(|row| row["id"].as_str() == Some(target)).expect("the hovered instance");
        assert_eq!(row["hovered"].as_bool(), Some(true), "the per-instance hover flag keeps the host chrome right: {row}");
    }
}

#[test]
fn a_selected_and_hovered_entity_still_carries_both_flags() {
    let model = Model { surfaces: vec![quad(5, SurfaceClass::ExteriorWall)], ..Model::default() };
    let ids = vec!["5".to_string()];
    let (plain, _) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let (both, instances) = energy_model_scene_parts(&model, &EnergySceneStyle { selected_ids: &ids, hovered_ids: &ids, ..EnergySceneStyle::default() });
    assert_eq!(parsed(&both)[0]["data"]["colors"], parsed(&plain)[0]["data"]["colors"], "vertex colours stay on the class swatch");
    let rows = parsed(&instances);
    let row = &rows.as_array().expect("instances")[0];
    assert_eq!((row["selected"].as_bool(), row["hovered"].as_bool()), (Some(true), Some(true)), "both flags are still published for the host's chrome: {row}");
}
//#endregion 🧱️InteractionFlags


fn window_bay_fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/window-bays.json")).expect("window bay fixture")
}

fn fixture_ring(value: &Value) -> Vec<[f64; 3]> {
    value.as_array().unwrap().iter().map(|point| {
        std::array::from_fn(|axis| point[axis].as_f64().unwrap())
    }).collect()
}

#[test]
fn scene_window_bays_preserve_order_and_exact_geometry() {
    let law = window_bay_fixture();
    let surfaces = law["surfaces"].as_array().unwrap().iter().map(|row| Surface {
        vertices_m: fixture_ring(&row["ring"]),
        ..quad(row["id"].as_u64().unwrap() as u32, SurfaceClass::ExteriorWall)
    }).collect();
    let fenestrations = law["windows"].as_array().unwrap().iter().map(|row| {
        let mut window = authored_window(row["id"].as_u64().unwrap() as u32, row["host"].as_u64().unwrap() as u32, fixture_ring(&row["ring"]));
        window.area_m2 = row["area"].as_f64().unwrap();
        window.height_m = row["height"].as_f64().unwrap();
        window.sill_height_m = row["sill"].as_f64().unwrap();
        window
    }).collect();
    let model = Model { surfaces, fenestrations, ..Model::default() };
    let (meshes, instances) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let meshes = parsed(&meshes);
    let actual: Vec<_> = meshes.as_array().unwrap().iter().filter(|row| row["id"].as_str().unwrap().starts_with(ENERGY_SCENE_FENESTRATION_MESH_PREFIX)).collect();
    let expected = law["rendered"].as_array().unwrap();
    assert_eq!(actual.len(), expected.len());
    let resolved: Vec<_> = model.fenestrations.iter().filter_map(|window| model_fenestration_polygon(&model, window)).collect();
    assert_eq!(resolved.len(), expected.len());
    assert!(fenestration_polygon(&model.surfaces[3], &model.fenestrations[5], 0, 1).is_none());
    for (ring, row) in resolved.into_iter().zip(expected) {
        let expected_ring = fixture_ring(&row["ring"]);
        assert_eq!(ring.len(), expected_ring.len());
        for (observed, expected) in ring.into_iter().flatten().zip(expected_ring.into_iter().flatten()) {
            assert!((observed - expected).abs() < 1e-10);
        }
    }
    let instances = parsed(&instances);
    let instance_ids: Vec<_> = instances.as_array().unwrap().iter().filter(|row| row["objectKind"] == ENERGY_SCENE_OBJECT_KIND_FENESTRATION).map(|row| row["id"].as_str().unwrap()).collect();
    let expected_ids: Vec<_> = expected.iter().map(|row| row["id"].to_string()).collect();
    assert_eq!(instance_ids, expected_ids.iter().map(String::as_str).collect::<Vec<_>>());
    for (mesh, expected) in actual.into_iter().zip(expected) {
        assert_eq!(mesh["id"], format!("{ENERGY_SCENE_FENESTRATION_MESH_PREFIX}{}", expected["id"]));
        let ring = fixture_ring(&expected["ring"]);
        let corners: Vec<_> = (1..ring.len() - 1).flat_map(|i| [ring[0], ring[i], ring[i + 1]]).flatten().collect();
        let data = mesh["data"]["positions"].as_array().unwrap();
        assert_eq!(data.len(), corners.len());
        for (observed, expected) in data.iter().zip(corners) {
            assert!((observed.as_f64().unwrap() - expected).abs() < 1e-10);
        }
    }
}

use std::cell::Cell;

struct CountedSceneModel {
    model: Model,
    surface_reads: Cell<usize>,
    window_reads: Cell<usize>,
}
impl EnergySceneModel for CountedSceneModel {
    fn name(&self) -> &str { &self.model.name }
    fn surfaces(&self) -> impl Iterator<Item = EnergySceneSurface<'_>> {
        self.model.surfaces().inspect(|_| self.surface_reads.set(self.surface_reads.get() + 1))
    }
    fn fenestrations(&self) -> impl Iterator<Item = EnergySceneWindow<'_>> {
        self.model.fenestrations().inspect(|_| self.window_reads.set(self.window_reads.get() + 1))
    }
    fn doors(&self) -> impl Iterator<Item = EnergySceneDoor<'_>> { self.model.doors() }
    fn shading_surfaces(&self) -> impl Iterator<Item = EnergySceneShading<'_>> { self.model.shading_surfaces() }
    fn zones(&self) -> impl Iterator<Item = EnergySceneZone<'_>> { self.model.zones() }
}

#[test]
fn scene_indexes_zone_hull_members_in_one_surface_pass() {
    let zones: Vec<_> = (1..=128).map(|id| zone(id, "Volume")).collect();
    let mut surfaces = Vec::new();
    for (plane, triangle) in [
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ].into_iter().enumerate() {
        for id in (1..=128).rev() {
            let mut surface = quad(1000 + plane as u32 * 128 + id, SurfaceClass::ExteriorWall);
            surface.zone_id = EntityId(id);
            surface.vertices_m = triangle.map(|[x, y, z]| [x + f64::from(id) * 2.0, y, z]).to_vec();
            surfaces.push(surface);
        }
    }
    let model = CountedSceneModel { model: Model { zones, surfaces, ..Model::default() }, surface_reads: Cell::new(0), window_reads: Cell::new(0) };
    let (meshes, _) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let meshes = parsed(&meshes);
    let meshes = meshes.as_array().unwrap();
    assert_eq!(model.surface_reads.get(), 256);
    assert_eq!(meshes.len(), 256 + 128);
    for (index, mesh) in meshes[256..].iter().enumerate() {
        let id = (index + 1) as u32;
        let points = zone_hull_points(&model.model, EntityId(id));
        let triangles = convex_hull_triangles(&points).unwrap();
        let name = format!("{ENERGY_SCENE_ZONE_MESH_PREFIX}{id}");
        assert_eq!(*mesh, triangles_mesh(&name, &triangles, ENERGY_SCENE_ZONE_COLOR).unwrap());
    }
}

#[test]
fn scene_window_bays_visit_borrowed_rows_linearly() {
    let law = window_bay_fixture();
    let dense = &law["dense"];
    let windows = dense["windows"].as_u64().unwrap() as usize;
    let width = dense["wallSpan"].as_f64().unwrap();
    let host = Surface {
        vertices_m: vec![[0.0, 0.0, 0.0], [width, 0.0, 0.0], [width, 0.0, 3.0], [0.0, 0.0, 3.0]],
        ..quad(40, SurfaceClass::ExteriorWall)
    };
    let fenestrations = (0..windows).map(|rank| Fenestration {
        area_m2: 1.0, height_m: 1.0, sill_height_m: 0.5,
        ..authored_window(50 + rank as u32, 40, Vec::new())
    }).collect();
    let model = CountedSceneModel { model: Model { surfaces: vec![host], fenestrations, ..Model::default() }, surface_reads: Cell::new(0), window_reads: Cell::new(0) };
    let (meshes, _) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    assert_eq!(parsed(&meshes).as_array().unwrap().len(), windows + 1);
    assert_eq!(model.surface_reads.get(), dense["surfaceReads"].as_u64().unwrap() as usize);
    assert_eq!(model.window_reads.get(), dense["windowReads"].as_u64().unwrap() as usize);
}


#[test]
fn concave_scene_faces_preserve_the_notch_and_follow_input_winding() {
    let law: Value = serde_json::from_str(include_str!("../🧫️fixtures/concave-scene.json")).unwrap();
    let translation = law["translatedBy"].as_f64().unwrap();
    let ring = |label: &str| law[label].as_array().unwrap().iter().map(|point| {
        [point[0].as_f64().unwrap() + translation, 0.0, point[1].as_f64().unwrap() + translation]
    }).collect::<Vec<_>>();
    let mut outline = ring("ring");
    let notch = [law["notch"][0].as_f64().unwrap() + translation, 0.0, law["notch"][1].as_f64().unwrap() + translation];
    let expected = law["area"].as_f64().unwrap();
    for normal_sign in [-1.0, 1.0] {
        let surface = Surface { vertices_m: outline.clone(), ..quad(40, SurfaceClass::ExteriorWall) };
        let window = authored_window(50, 40, outline.clone());
        let model = Model { surfaces: vec![surface], fenestrations: vec![window], ..Model::default() };
        let (meshes, _) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
        let decoded = parsed(&meshes);
        let rows = decoded.as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for row in rows {
            let positions = row["data"]["positions"].as_array().unwrap();
            let cross = |a: [f64; 3], b: [f64; 3], c: [f64; 3]| cross3(sub3(b, a), sub3(c, a))[1];
            let mut area = 0.0;
            for triangle in positions.chunks_exact(9) {
                let corner = |i: usize| std::array::from_fn(|axis| triangle[i * 3 + axis].as_f64().unwrap());
                let (a, b, c) = (corner(0), corner(1), corner(2));
                let twice = cross(a, b, c) * normal_sign;
                assert!(twice > 0.0);
                assert!([cross(a, b, notch), cross(b, c, notch), cross(c, a, notch)].into_iter().any(|side| side * normal_sign < 0.0));
                area += twice / 2.0;
            }
            assert!((area - expected).abs() < 1e-10);
        }
        outline.reverse();
    }
    assert!(polygon_mesh("crossed", &ring("crossed"), ENERGY_SCENE_FENESTRATION_COLOR).is_none());
}

#[test]
fn authored_window_shades_render_without_editable_targets() {
    let law: Value = serde_json::from_str(include_str!("🔣️window-shade.json")).unwrap();
    let mut window = authored_window(20, 10, serde_json::from_value(law["window"].clone()).unwrap());
    window.overhang_depth_m = law["overhangDepth"].as_f64().unwrap();
    window.overhang_offset_m = law["overhangOffset"].as_f64().unwrap();
    window.fin_depth_m = law["finDepth"].as_f64().unwrap();
    window.fin_offset_m = law["finOffset"].as_f64().unwrap();
    let mut model = Model { surfaces: vec![quad(10, SurfaceClass::ExteriorWall)], fenestrations: vec![window], ..Model::default() };
    let revision = energy_model_fit_revision(&model);
    let (meshes, instances) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let meshes = parsed(&meshes);
    let shades: Vec<_> = meshes.as_array().unwrap().iter().filter(|mesh| mesh["id"].as_str().unwrap().starts_with("energy-window-shade-20-")).collect();
    assert_eq!(shades.len(), law["shadeCount"].as_u64().unwrap() as usize);
    for shade in &shades {
        assert_eq!(shade["data"]["indices"].as_array().unwrap().len(), 6);
        let instance = parsed(&instances).as_array().unwrap().iter().find(|row| row["meshId"] == shade["id"]).unwrap().clone();
        assert_eq!(instance["disabled"], true);
        assert_ne!(instance["id"], "20");
    }
    let positions = shades[0]["data"]["positions"].as_array().unwrap();
    assert!(positions.chunks_exact(3).any(|p| (p[1].as_f64().unwrap() + 1.0).abs() < 1e-9 && (p[2].as_f64().unwrap() - 2.25).abs() < 1e-9));
    let (min, _) = energy_model_bounds(&model).unwrap();
    assert!((min[1] + 1.0).abs() < 1e-9);
    model.fenestrations[0].overhang_depth_m = 0.0;
    assert_ne!(energy_model_fit_revision(&model), revision);
    let (meshes, _) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    assert_eq!(parsed(&meshes).as_array().unwrap().iter().filter(|mesh| mesh["id"].as_str().unwrap().starts_with("energy-window-shade-20-")).count(), 2);
}

#[test]
fn unshaded_apertures_skip_shade_storage_and_shades_use_host_plane() {
    let host = quad(10, SurfaceClass::ExteriorWall);
    let mut window = authored_window(20, 10, vec![[1.0, 0.01, 0.5], [3.0, 0.01, 0.5], [3.0, 0.01, 2.0], [1.0, 0.01, 2.0]]);
    let empty = window_shades(&host.vertices_m, (&window).into(), &window.vertices_m);
    assert!(empty.is_empty());
    assert_eq!(empty.capacity(), 0);
    window.overhang_depth_m = 1.0;
    assert!(window_shades(&host.vertices_m, (&window).into(), &window.vertices_m).is_empty());
    for vertex in &mut window.vertices_m { vertex[1] = 0.0; }
    assert_eq!(window_shades(&host.vertices_m, (&window).into(), &window.vertices_m).len(), 1);
}

#[test]
fn shaded_bay_bounds_preserve_unshaded_sibling_rank() {
    let host = quad(10, SurfaceClass::ExteriorWall);
    let mut first = authored_window(20, 10, Vec::new());
    first.area_m2 = 1.0;
    first.height_m = 1.0;
    let mut second = first.clone();
    second.id = EntityId(21);
    second.fin_depth_m = 0.5;
    second.fin_offset_m = 4.0;
    let model = Model { surfaces: vec![host], fenestrations: vec![first, second], ..Model::default() };
    let (meshes, _) = energy_model_scene_parts(&model, &EnergySceneStyle::default());
    let meshes = parsed(&meshes);
    let shade = meshes.as_array().unwrap().iter().find(|row| row["id"] == "energy-window-shade-21-2").unwrap();
    let positions = shade["data"]["positions"].as_array().unwrap();
    let (min, max) = energy_model_bounds(&model).unwrap();
    assert!(max[0] > 4.0);
    assert!((max[0] - positions[0].as_f64().unwrap()).abs() < 1e-9);
    for vertex in positions.chunks_exact(3) {
        for axis in 0..3 {
            let coordinate = vertex[axis].as_f64().unwrap();
            assert!(coordinate >= min[axis] - 1e-9 && coordinate <= max[axis] + 1e-9);
        }
    }
}


#[test]
fn mixed_door_preview_preserves_authored_rings_and_bays() {
    let law: Value = serde_json::from_str(include_str!("../🧫️fixtures/door-preview.json")).unwrap();
    let host = Surface { vertices_m: serde_json::from_value(law["host"].clone()).unwrap(), ..quad(10, SurfaceClass::ExteriorWall) };
    let mut window = authored_window(30, 10, Vec::new());
    window.area_m2 = 1.0; window.height_m = 1.0; window.sill_height_m = 0.5;
    let ring: Vec<[f64; 3]> = serde_json::from_value(law["authored"].clone()).unwrap();
    let door = crate::model::Door { id: EntityId(30), name: "Door".into(), surface_id: EntityId(10), construction_id: EntityId(1), area_m2: 2.42, height_m: 2.2, sill_height_m: 0.0, vertices_m: ring.clone() };
    let model = Model { surfaces: vec![host], fenestrations: vec![window], doors: vec![door], ..Model::default() };
    let placed = model_fenestration_polygon(&model, &model.fenestrations[0]).unwrap();
    let expected: Vec<[f64; 3]> = serde_json::from_value(law["window"].clone()).unwrap();
    for (actual, base) in placed.iter().zip(expected) { for axis in 0..3 { assert!((actual[axis] - base[axis]).abs() < 1e-9); } }
    let rendered = doors::model_door_polygon(&model, &model.doors[0]).unwrap();
    for (actual, original) in rendered.iter().zip(&ring) {
        for axis in 0..3 { assert!((actual[axis] - original[axis] - law["lift"][axis].as_f64().unwrap()).abs() < 1e-9); }
    }
    let selected = vec![law["targets"]["door"].as_str().unwrap().to_owned()];
    let (meshes, instances) = energy_model_scene_parts(&model, &EnergySceneStyle { selected_ids: &selected, ..Default::default() });
    assert!(parsed(&meshes).as_array().unwrap().iter().any(|row| row["id"] == "energy-door-30"));
    assert!(parsed(&instances).as_array().unwrap().iter().any(|row| row["id"] == "d30" && row["objectKind"] == "door" && row["interactionGranularityId"] == "door" && row["selected"] == true));
    assert!(parsed(&instances).as_array().unwrap().iter().any(|row| row["id"] == "30" && row["objectKind"] == "fenestration" && row["selected"] == false));
    let mut parametric = model.clone(); parametric.doors[0].vertices_m.clear(); parametric.doors[0].area_m2 = 2.0; parametric.doors[0].height_m = 2.0;
    let placed_door = doors::model_door_polygon(&parametric, &parametric.doors[0]).unwrap();
    let expected_door: Vec<[f64; 3]> = serde_json::from_value(law["parametricDoor"].clone()).unwrap();
    for (actual, expected) in placed_door.iter().zip(expected_door) { for axis in 0..3 { assert!((actual[axis] - expected[axis]).abs() < 1e-9); } }
    let before = energy_model_fit_revision(&model);
    let mut changed = model.clone(); changed.doors[0].vertices_m[0][0] += 0.1;
    assert_ne!(before, energy_model_fit_revision(&changed));
    let (min, _) = energy_model_bounds(&model).unwrap();
    assert!(min[1] <= -0.005);
}
