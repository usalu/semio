/// 🏷️ Marker clusters, caption decluttering, the map ground with its ice and the proportional wheel zoom.

use super::{label_box, Marker};
use canvas::Point;

const LAYOUT_ZOOM: f64 = 4096.0;

fn pin_host(pins: &[(String, f64, f64, String)]) -> super::MapHost {
    let mut host = overlay_host();
    host.set_camera(0.0, 0.0, LAYOUT_ZOOM);
    let mut descriptor = host.policy().descriptor().clone();
    descriptor.labels.span_floor_deg = host.viewport_span_degrees();
    host.set_extension(super::Arc::new(super::DefaultMapExtension::with_policy(super::DescribedMapPolicy::new(descriptor))));
    let rows: Vec<serde_json::Value> = pins.iter().map(|(id, x, y, label)| serde_json::json!({ "id": id, "coordinates": [lon_lat_at(&host, *x, *y)], "label": label })).collect();
    host.sync_map_json(&serde_json::json!({ "overlays": { "pins": rows } }).to_string()).expect("sync");
    host
}

fn marker_members(host: &super::MapHost, pins: &[(String, f64, f64, String)]) -> Vec<Vec<String>> {
    let layout = host.overlay_layout();
    layout
        .markers
        .iter()
        .enumerate()
        .map(|(index, marker)| {
            let seed = host.overlay_order["pins"][marker.feature].clone();
            if marker.count == 1 {
                return vec![seed];
            }
            pins.iter().filter(|pin| layout.swallowed[marker.layer].get(&pin.0) == Some(&index)).map(|pin| pin.0.clone()).collect()
        })
        .collect()
}

fn caption_side(marker: &Marker) -> &'static str {
    match marker.label {
        None => "hidden",
        Some(offset) if offset.x > 0.0 => "right",
        Some(offset) if offset.x < -marker.radius * 2.0 && offset.y.abs() < marker.radius => "left",
        Some(offset) if offset.y < 0.0 => "above",
        Some(_) => "below",
    }
}

#[test]
fn overlay_layout_fixture_clusters_and_places_captions() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🏷️overlay-layout/🔣️.json")).expect("layout fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let pins: Vec<(String, f64, f64, String)> = case["pins"].as_array().expect("pins").iter().map(|pin| (pin[0].as_str().expect("id").into(), pin[1].as_f64().expect("x"), pin[2].as_f64().expect("y"), "Reused steel".into())).collect();
        let mut host = pin_host(&pins);
        let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap_or_default();
        host.sync_interaction("pin", &selected, case["hovered"].as_str());
        if !case["markers"].is_null() {
            assert_eq!(serde_json::json!(marker_members(&host, &pins)), case["markers"], "{case}");
        }
        for (id, side) in case["captions"].as_object().into_iter().flatten() {
            let layout = host.overlay_layout();
            let marker = layout.markers.iter().find(|marker| &host.overlay_order["pins"][marker.feature] == id).expect("marker");
            assert_eq!(caption_side(marker), side.as_str().expect("side"), "{case} {id}");
        }
    }
}

#[test]
fn selected_captions_take_their_slot_before_earlier_ones() {
    let pins: Vec<(String, f64, f64, String)> = [("a", 400.0, 300.0), ("b", 400.0, 320.0), ("c", 400.0, 280.0)].into_iter().map(|(id, x, y)| (id.into(), x, y, "Reused timber beam".into())).collect();
    let mut host = pin_host(&pins);
    host.sync_interaction("pin", &["c".to_string()], None);
    let layout = host.overlay_layout();
    assert_eq!(layout.markers.iter().filter(|marker| marker.selected).map(caption_side).collect::<Vec<_>>(), ["right"]);
}

/// 📐️ The area two boxes share.
fn overlap(a: &super::Rect, b: &super::Rect) -> f64 {
    (a.x1().min(b.x1()) - a.x0().max(b.x0())).max(0.0) * (a.y1().min(b.y1()) - a.y0().max(b.y0())).max(0.0)
}

/// 🔎️ Checked pair by pair, without the box grid: no placed caption overlaps a caption or a marker, and panning keeps every decision.
#[test]
fn seeded_captions_never_overlap_and_do_not_move_on_pan() {
    let mut state = 23_u64;
    let pins: Vec<(String, f64, f64, String)> = (0..600).map(|index| (format!("p{index:03}"), next_unit(&mut state) * 800.0, next_unit(&mut state) * 600.0, format!("Component {index}"))).collect();
    let mut host = pin_host(&pins);
    let layout = host.overlay_layout();
    let at = |marker: &Marker| Point::new(marker.world.x * LAYOUT_ZOOM, -marker.world.y * LAYOUT_ZOOM);
    let markers: Vec<super::Rect> = layout.markers.iter().map(|marker| super::Rect::new(at(marker).x - marker.radius, at(marker).y - marker.radius, at(marker).x + marker.radius, at(marker).y + marker.radius)).collect();
    let captions: Vec<super::Rect> = layout
        .markers
        .iter()
        .filter_map(|marker| marker.label.map(|offset| label_box(&pins.iter().find(|pin| pin.0 == host.overlay_order["pins"][marker.feature]).expect("pin").3, layout.label_px[marker.layer], Point::new(at(marker).x + offset.x, at(marker).y + offset.y))))
        .collect();
    assert!(captions.len() > 20, "{} captions", captions.len());
    for (index, caption) in captions.iter().enumerate() {
        assert!(captions[index + 1..].iter().chain(&markers).all(|other| overlap(caption, other) == 0.0), "caption {index}");
    }
    assert_eq!(layout.markers.iter().map(|marker| marker.count).sum::<usize>(), 600);
    host.set_camera(0.03, -0.02, LAYOUT_ZOOM);
    assert!(super::Arc::ptr_eq(&layout, &host.overlay_layout()), "a pan reuses the layout");
}

#[test]
fn clusters_are_picked_zoomed_apart_and_selected_with_their_members() {
    let pins: Vec<(String, f64, f64, String)> = [("a", 400.0, 300.0), ("b", 406.0, 302.0), ("twin-1", 200.0, 200.0), ("twin-2", 200.0, 200.0)].into_iter().map(|(id, x, y)| (id.into(), x, y, String::new())).collect();
    let mut host = pin_host(&pins);
    let hit = parsed(&host.hit_test_feature_json(400.0, 300.0));
    assert_eq!((hit["kind"].as_str(), hit["id"].as_str(), hit["count"].as_u64()), (Some(super::MAP_CLUSTER_KIND), Some("a"), Some(2)));
    let rows = parsed(&host.features_in_rect_json(396.0, 296.0, 402.0, 301.0, true));
    assert_eq!(rows["pins"], serde_json::json!(["a", "b"]), "a marquee over the cluster marker selects its members");
    let [x, y, zoom] = host.cluster_camera_at(400.0, 300.0).expect("cluster camera");
    assert!(zoom >= LAYOUT_ZOOM * 2.0);
    host.set_camera(x, y, zoom);
    assert_eq!(host.overlay_layout().markers.iter().filter(|marker| marker.count > 1).count(), 1, "only the identical places stay clustered");
    host.set_camera(0.0, 0.0, LAYOUT_ZOOM);
    let [x, y, zoom] = host.cluster_camera_at(200.0, 200.0).expect("twin camera");
    assert_eq!(zoom, super::MAP_CAMERA_ZOOM_MAX);
    host.set_camera(x, y, zoom);
    assert_eq!(parsed(&host.hit_test_feature_json(400.0, 300.0))["kind"], "pin", "at the deepest zoom identical places pick as one feature");
    assert_eq!(host.cluster_camera_at(400.0, 300.0), None);
}

#[test]
fn a_line_under_a_cluster_disc_does_not_take_its_click() {
    let mut host = overlay_host();
    host.set_camera(0.0, 0.0, LAYOUT_ZOOM);
    let at = |x: f64, y: f64| lon_lat_at(&host, x, y);
    let pins: Vec<serde_json::Value> = (0..40).map(|index| serde_json::json!({ "id": format!("pin-{index:02}"), "coordinates": [at(400.0 + f64::from(index % 4), 300.0)] })).collect();
    let paths = serde_json::json!([{ "id": "under", "coordinates": [at(300.0, 304.0), at(500.0, 304.0)] }]);
    host.sync_map_json(&serde_json::json!({ "overlays": { "pins": pins, "paths": paths } }).to_string()).expect("sync");
    assert_eq!(parsed(&host.hit_test_feature_json(402.0, 304.0))["kind"], super::MAP_CLUSTER_KIND);
    assert_eq!(parsed(&host.hit_test_feature_json(470.0, 304.0))["id"], "under");
}

#[test]
fn basemap_captions_keep_clear_of_overlay_boxes() {
    let viewport = Viewport { width: 800, height: 600, dpr: 1.0 };
    let mut boxes = super::BoxGrid::default();
    boxes.insert(super::Rect::new(96.0, 96.0, 112.0, 112.0));
    let mut declutter = super::LabelDeclutter::for_viewport(&viewport, 10, boxes);
    assert!(!declutter.try_place("Zürich", Point::new(80.0, 104.0), 12.0));
    assert!(declutter.try_place("Zürich", Point::new(120.0, 104.0), 12.0));
}

#[test]
fn wheel_zoom_is_proportional_to_the_travel() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎡️wheel-zoom/🔣️.json")).expect("wheel fixture");
    for case in fixture["zoom"].as_array().expect("zoom") {
        let mut host = overlay_host();
        host.set_camera(0.0, 0.0, LAYOUT_ZOOM);
        host.wheel_screen(400.0, 300.0, case["px"].as_f64().expect("px"));
        let levels = (host.camera.zoom / LAYOUT_ZOOM).log2();
        assert!((levels - case["levels"].as_f64().expect("levels")).abs() < 1e-9, "{case}: {levels}");
    }
}

fn square_feature(class: &str, from: f64, to: f64) -> super::vector_tiles::VectorFeature {
    use super::vector_tiles::{GeomType, VectorFeature};
    VectorFeature { id: None, geom_type: GeomType::Polygon, rings: vec![vec![(from, from), (to, from), (to, to), (from, to)]], lines: vec![], points: vec![], properties: [("class".to_string(), class.into())].into_iter().collect() }
}

#[test]
fn ground_is_land_and_ice_has_its_own_tint() {
    use super::canvas::draw_list::{DrawListOptions, scene_draw_list_json};
    use super::vector_tiles::{VectorLayer, VectorTile, DEFAULT_MVT_EXTENT};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧊️map-ground/🔣️.json")).expect("ground fixture");
    let rgb = |value: &serde_json::Value| -> [u8; 3] { serde_json::from_value(value.clone()).expect("rgb") };
    for case in fixture["ice"].as_array().expect("ice") {
        let [r, g, b] = rgb(&case["land"]);
        let ice = super::ice_of(super::Color::from_rgba8(r, g, b, 255)).to_rgba8();
        assert_eq!([ice.r, ice.g, ice.b], rgb(&case["ice"]), "{case}");
    }
    let layer = |name: &str, role| super::MapSourceLayer { name: name.into(), role: Some(role), draw_rank: 0, label_rank: None };
    let mut descriptor = super::MapPolicyDescriptor::neutral();
    descriptor.layers = vec![layer("water", super::MapLayerRole::WaterArea), layer("landcover", super::MapLayerRole::LandCover)];
    descriptor.feature_keys.class = "class".into();
    descriptor.ice_classes = vec!["ice".into()];
    let mut host = super::MapHost::with_extension(super::Arc::new(super::DefaultMapExtension::with_policy(super::DescribedMapPolicy::new(descriptor))));
    host.set_size(800, 600, 1.0);
    host.fit_world_camera();
    host.set_render_mode("vector");
    host.set_map_theme_from_json(&fixture["theme"].to_string()).expect("theme");
    let tile_layer = |name: &str, feature| VectorLayer { name: name.into(), extent: DEFAULT_MVT_EXTENT, features: vec![feature] };
    host.tiles.vector_tiles.insert("0/0/0".into(), VectorTile { layers: vec![tile_layer("water", square_feature("ocean", 100.0, 900.0)), tile_layer("landcover", square_feature("ice", 1000.0, 3000.0))] });
    let list: serde_json::Value = serde_json::from_str(&scene_draw_list_json(&host.build_vector_scene(), DrawListOptions::default())).expect("draw list");
    let fills: Vec<&serde_json::Value> = list["commands"].as_array().expect("commands").iter().filter(|command| command[0] == "f").map(|command| &command[2]).collect();
    let expected: Vec<[u8; 3]> = fixture["coloredFills"].as_array().expect("fills").iter().map(rgb).collect();
    let painted: Vec<[u8; 3]> = fills.iter().map(|brush| serde_json::from_value::<[u8; 4]>((*brush).clone()).map(|[r, g, b, _]| [r, g, b]).expect("rgba")).collect();
    assert_eq!(painted, expected, "{fills:?}");
}

#[test]
fn selected_and_hovered_features_are_outlined_above_every_layer() {
    use super::canvas::draw_list::{DrawListOptions, scene_draw_list_json};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🖍️overlay-marks/🔣️.json")).expect("marks fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut host = overlay_host();
        host.set_camera(0.0, 0.0, LAYOUT_ZOOM);
        let ring = |points: &[[f64; 2]]| points.iter().map(|[x, y]| lon_lat_at(&host, *x, *y)).collect::<Vec<_>>();
        let rows = |key: &str| -> Vec<Vec<[f64; 2]>> {
            let value = &fixture["zone"][key];
            serde_json::from_value(if key == "outer" { serde_json::json!([value]) } else { value.clone() }).expect("zone rings")
        };
        let overlays = serde_json::json!({ "overlays": {
            "zones": [{ "id": "zone", "color": "#102030", "coordinates": ring(&rows("outer")[0]), "holes": rows("holes").iter().map(|hole| ring(hole)).collect::<Vec<_>>() }],
            "paths": [{ "id": "path", "color": "#405060", "coordinates": ring(&[[100.0, 400.0], [300.0, 400.0]]) }]
        } });
        let mut descriptor = host.policy().descriptor().clone();
        descriptor.overlays[0].granularity = Some("zone".into());
        host.set_extension(super::Arc::new(super::DefaultMapExtension::with_policy(super::DescribedMapPolicy::new(descriptor))));
        host.sync_map_json(&overlays.to_string()).expect("sync");
        let ids: Vec<String> = serde_json::from_value(case["selected"].clone()).expect("selected");
        host.sync_interaction(case["granularity"].as_str().expect("granularity"), &ids, case["hovered"].as_str());
        let list: serde_json::Value = serde_json::from_str(&scene_draw_list_json(&host.build_vector_scene(), DrawListOptions::default())).expect("draw list");
        let widths: Vec<f64> = list["commands"].as_array().expect("commands").iter().filter(|command| command[0] == "s").map(|command| command[1].as_f64().expect("width")).collect();
        assert_eq!(serde_json::json!(widths), case["strokeWidths"], "{case}");
        let zone = host.overlays.features("zones").next().expect("zone");
        let path = host.overlay_path(super::MapOverlayGeometry::Area, zone).expect("zone path");
        assert_eq!(serde_json::json!(path.elements().len()), fixture["zone"]["pathElements"], "{case}");
    }
}
