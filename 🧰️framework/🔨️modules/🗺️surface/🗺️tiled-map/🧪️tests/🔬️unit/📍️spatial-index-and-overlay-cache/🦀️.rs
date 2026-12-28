/// 📍️ Spatial index, overlay scene cache and tile eviction: the indexed and cached paths against the brute-force paths, and their timings.

fn picking_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/📍️overlay-picking/🔣️.json")).expect("overlay picking fixture")
}

fn picking_host() -> super::MapHost {
    let fixture = picking_fixture();
    let overlays: Vec<super::MapOverlayLayer> = serde_json::from_value(fixture["layers"].clone()).expect("layers");
    let descriptor = super::MapPolicyDescriptor { overlays, ..super::MapPolicyDescriptor::neutral() };
    let mut host = super::MapHost::with_extension(super::Arc::new(super::DefaultMapExtension::with_policy(super::DescribedMapPolicy::new(descriptor))));
    host.set_size(800, 600, 1.0);
    host.set_camera(0.047, -0.29, 3000.0);
    host
}

fn lon_lat_at(host: &super::MapHost, x: f64, y: f64) -> serde_json::Value {
    serde_json::from_str(&host.lon_lat_at_screen_json(x, y)).expect("lon lat")
}

fn brute_points(host: &super::MapHost, feature: &super::MapOverlayFeature) -> Vec<super::Point> {
    feature
        .coordinates
        .iter()
        .map(|[lon, lat]| {
            let world = lonlat_to_world(*lon, *lat);
            let (x, y) = host.world_to_screen_point(world.x, world.y);
            super::Point::new(x, y)
        })
        .collect()
}

fn brute_holes(host: &super::MapHost, feature: &super::MapOverlayFeature) -> Vec<Vec<super::Point>> {
    feature.holes.iter().map(|hole| brute_points(host, &super::MapOverlayFeature { coordinates: hole.clone(), ..Default::default() })).collect()
}

fn brute_hit(host: &super::MapHost, sx: f64, sy: f64) -> serde_json::Value {
    let mut best: Option<(String, String, (bool, f64, f64))> = None;
    let layers: Vec<&super::MapOverlayLayer> = host.pickable_overlays().collect();
    for layer in layers.into_iter().rev() {
        for feature in host.overlays.features(&layer.id) {
            let Some(distance) = super::map_overlay_distance(layer.geometry, &brute_points(host, feature), &brute_holes(host, feature), sx, sy) else {
                continue;
            };
            let disc = if layer.geometry == super::MapOverlayGeometry::Point { layer.point_radius } else { 0.0 };
            let rank = (layer.geometry == super::MapOverlayGeometry::Area && distance == 0.0, (distance - disc).max(0.0), if disc > 0.0 { distance } else { 0.0 });
            let granularity = layer.granularity.as_deref();
            if distance <= layer.hit_radius_px && best.as_ref().is_none_or(|(kind, _, nearest)| (rank.0, rank.1) < (nearest.0, nearest.1) || (granularity == Some(kind.as_str()) && rank < *nearest)) {
                best = Some((layer.granularity.clone().expect("granularity"), feature.id.clone(), rank));
            }
        }
    }
    best.map_or(serde_json::Value::Null, |(kind, id, _)| serde_json::json!({ "kind": kind, "id": id }))
}

fn brute_rows(host: &super::MapHost, admits: impl Fn(super::MapOverlayGeometry, &[super::Point], &[Vec<super::Point>]) -> bool) -> serde_json::Value {
    let rows = host.pickable_overlays().map(|layer| {
        let ids: Vec<&str> = host
            .overlays
            .features(&layer.id)
            .filter(|feature| {
                let points = brute_points(host, feature);
                let enough = if layer.geometry == super::MapOverlayGeometry::Point { !points.is_empty() } else { points.len() >= 2 };
                enough && admits(layer.geometry, &points, &brute_holes(host, feature))
            })
            .map(|feature| feature.id.as_str())
            .collect();
        (layer.id.clone(), serde_json::json!(ids))
    });
    serde_json::Value::Object(rows.collect())
}

fn brute_rect(host: &super::MapHost, a: [f64; 2], b: [f64; 2], crossing: bool) -> serde_json::Value {
    let (min_x, max_x, min_y, max_y) = (a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
    let inside = |p: &super::Point| p.x >= min_x && p.x <= max_x && p.y >= min_y && p.y <= max_y;
    brute_rows(host, |geometry, points, holes| match geometry {
        super::MapOverlayGeometry::Point => inside(&points[0]),
        _ if crossing => super::map_overlay_outline(geometry, points, holes).iter().any(|edge| super::map_polyline_intersects_rect(edge, min_x, min_y, max_x, max_y)),
        _ => points.iter().all(inside),
    })
}

fn brute_lasso(host: &super::MapHost, lasso: &[[f64; 2]], crossing: bool) -> serde_json::Value {
    let polygon: Vec<super::Point> = lasso.iter().map(|[x, y]| super::Point::new(*x, *y)).collect();
    brute_rows(host, |geometry, points, holes| match geometry {
        super::MapOverlayGeometry::Point => super::map_point_in_polygon(points[0].x, points[0].y, &polygon),
        _ if crossing => super::map_overlay_outline(geometry, points, holes).iter().any(|edge| super::map_polyline_intersects_polygon(edge, &polygon)),
        _ => points.iter().all(|p| super::map_point_in_polygon(p.x, p.y, &polygon)),
    })
}

fn parsed(json: &str) -> serde_json::Value {
    serde_json::from_str(json).expect("host json")
}

#[test]
fn overlay_picking_fixture_matches_the_indexed_and_the_brute_force_paths() {
    let fixture = picking_fixture();
    let mut host = picking_host();
    let mut overlays = serde_json::Map::new();
    for (layer, features) in fixture["features"].as_object().expect("features") {
        let rows: Vec<serde_json::Value> = features
            .as_array()
            .expect("rows")
            .iter()
            .map(|feature| {
                let coordinates: Vec<serde_json::Value> = feature["points"].as_array().expect("points").iter().map(|p| lon_lat_at(&host, p[0].as_f64().expect("x"), p[1].as_f64().expect("y"))).collect();
                let holes: Vec<Vec<serde_json::Value>> = feature["holes"].as_array().into_iter().flatten().map(|hole| hole.as_array().expect("hole").iter().map(|p| lon_lat_at(&host, p[0].as_f64().expect("x"), p[1].as_f64().expect("y"))).collect()).collect();
                serde_json::json!({ "id": feature["id"], "coordinates": coordinates, "holes": holes })
            })
            .collect();
        overlays.insert(layer.clone(), rows.into());
    }
    host.sync_map_json(&serde_json::json!({ "overlays": overlays }).to_string()).expect("sync");

    for case in fixture["picks"].as_array().expect("picks") {
        let (x, y) = (case["at"][0].as_f64().expect("x"), case["at"][1].as_f64().expect("y"));
        assert_eq!(parsed(&host.hit_test_feature_json(x, y)), case["hit"], "{case}");
        assert_eq!(brute_hit(&host, x, y), case["hit"], "{case}");
    }
    for case in fixture["rects"].as_array().expect("rects") {
        let a: [f64; 2] = serde_json::from_value(case["from"].clone()).expect("from");
        let b: [f64; 2] = serde_json::from_value(case["to"].clone()).expect("to");
        let crossing = case["crossing"] == true;
        assert_eq!(parsed(&host.features_in_rect_json(a[0], a[1], b[0], b[1], crossing)), case["rows"], "{case}");
        assert_eq!(brute_rect(&host, a, b, crossing), case["rows"], "{case}");
    }
    for case in fixture["lassos"].as_array().expect("lassos") {
        let lasso: Vec<[f64; 2]> = serde_json::from_value(case["points"].clone()).expect("lasso");
        let crossing = case["crossing"] == true;
        assert_eq!(parsed(&host.features_in_polygon_json(&case["points"].to_string(), crossing)), case["rows"], "{case}");
        assert_eq!(brute_lasso(&host, &lasso, crossing), case["rows"], "{case}");
    }
}

fn next_unit(state: &mut u64) -> f64 {
    *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    (*state >> 11) as f64 / (1_u64 << 53) as f64
}

/// 🎲️ `count` deterministic features (60 % pins, 25 % paths, 15 % zones) over four viewport areas, a few of them viewport sized.
fn seeded_overlay_json(host: &super::MapHost, count: usize) -> String {
    let mut state = 7_u64;
    let mut layers: std::collections::BTreeMap<&str, Vec<serde_json::Value>> = std::collections::BTreeMap::new();
    for index in 0..count {
        let (x, y) = (next_unit(&mut state) * 1600.0 - 400.0, next_unit(&mut state) * 1200.0 - 300.0);
        let size = if index % 97 == 0 { 700.0 } else { 6.0 + next_unit(&mut state) * 30.0 };
        let (layer, offsets): (&str, &[[f64; 2]]) = match index % 20 {
            0..=11 => ("pins", &[[0.0, 0.0]]),
            12..=16 => ("paths", &[[0.0, 0.0], [1.0, 0.3], [1.4, 1.2]]),
            _ => ("zones", &[[0.0, 0.0], [1.0, 0.1], [0.9, 1.0], [0.1, 0.8]]),
        };
        let coordinates: Vec<serde_json::Value> = offsets.iter().map(|[dx, dy]| lon_lat_at(host, x + dx * size, y + dy * size)).collect();
        let label = (index % 10 == 0).then(|| format!("F{}", index % 50));
        layers.entry(layer).or_default().push(serde_json::json!({ "id": format!("f{index:05}"), "coordinates": coordinates, "label": label }));
    }
    serde_json::json!({ "overlays": layers }).to_string()
}

fn seeded_host(count: usize) -> super::MapHost {
    let mut host = picking_host();
    let json = seeded_overlay_json(&host, count);
    host.sync_map_json(&json).expect("sync");
    host
}

fn seeded_lasso(state: &mut u64) -> Vec<[f64; 2]> {
    let (cx, cy) = (next_unit(state) * 800.0, next_unit(state) * 600.0);
    (0..24).map(|step| {
        let (angle, radius) = (f64::from(step) / 24.0 * std::f64::consts::TAU, 20.0 + next_unit(state) * 180.0);
        [cx + angle.cos() * radius, cy + angle.sin() * radius]
    })
    .collect()
}

#[test]
fn indexed_queries_match_brute_force_on_seeded_features() {
    let mut host = seeded_host(600);
    let mut state = 11_u64;
    for round in 0..4 {
        for _ in 0..200 {
            let (x, y) = (next_unit(&mut state) * 800.0, next_unit(&mut state) * 600.0);
            assert_eq!(parsed(&host.hit_test_feature_json(x, y)), brute_hit(&host, x, y), "round {round} at {x} {y}");
        }
        for index in 0..20 {
            let a = [next_unit(&mut state) * 800.0, next_unit(&mut state) * 600.0];
            let b = [next_unit(&mut state) * 800.0, next_unit(&mut state) * 600.0];
            let crossing = index % 2 == 0;
            assert_eq!(parsed(&host.features_in_rect_json(a[0], a[1], b[0], b[1], crossing)), brute_rect(&host, a, b, crossing), "rect {a:?} {b:?}");
            let lasso = seeded_lasso(&mut state);
            assert_eq!(parsed(&host.features_in_polygon_json(&serde_json::json!(lasso).to_string(), crossing)), brute_lasso(&host, &lasso, crossing), "lasso {lasso:?}");
        }
        host.wheel_screen(200.0, 150.0, if round < 2 { 1.0 } else { -1.0 });
    }
}

#[test]
fn spatial_index_follows_the_synced_features() {
    let mut host = overlay_host();
    host.sync_map_json(ZURICH_PIN).expect("sync");
    let at = |host: &super::MapHost| {
        let world = lonlat_to_world(8.54, 47.37);
        host.world_to_screen_point(world.x, world.y)
    };
    let (x, y) = at(&host);
    assert_eq!(parsed(&host.hit_test_feature_json(x, y)), serde_json::json!({ "kind": "pin", "id": "zurich" }));
    host.sync_map_json(r#"{"overlays":{}}"#).expect("sync");
    assert_eq!(parsed(&host.hit_test_feature_json(x, y)), serde_json::Value::Null);
}

#[test]
fn tile_eviction_order_matches_the_brute_force_scan() {
    let mut state = 3_u64;
    let mut tiles: std::collections::BTreeMap<String, ()> = (0..600).map(|index| (format!("9/{index}/0"), ())).collect();
    let mut touch: std::collections::BTreeMap<String, u64> = tiles.keys().filter_map(|key| (next_unit(&mut state) > 0.1).then(|| (key.clone(), (next_unit(&mut state) * 50.0) as u64))).collect();
    let pinned: std::collections::BTreeSet<String> = tiles.keys().filter(|_| next_unit(&mut state) > 0.9).cloned().collect();
    let mut expected = tiles.clone();
    while expected.len() > super::MAX_MAP_TILE_CACHE_ENTRIES {
        let victim = expected.keys().filter(|key| !pinned.contains(key.as_str())).min_by_key(|key| touch.get(key.as_str()).copied().unwrap_or(0)).cloned().expect("victim");
        expected.remove(&victim);
    }
    super::retain_recent_tiles(&mut tiles, &mut touch, &pinned);
    assert_eq!(tiles, expected);
    assert!(touch.keys().all(|key| tiles.contains_key(key)));
}

/// 🍞️ Draw commands with their transforms applied to the coordinates, so a translated cached scene compares with a fresh one.
fn baked_commands(scene: &super::canvas::Scene) -> Vec<(String, Vec<f64>)> {
    use super::canvas::draw_list::{DrawListOptions, scene_draw_list_json};
    let list = parsed(&scene_draw_list_json(scene, DrawListOptions { decimals: 9, ..DrawListOptions::default() }));
    list["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .map(|command| {
            let tag = command[0].as_str().expect("tag");
            let (affine_at, shape_at, style): (usize, usize, &[usize]) = match tag {
                "f" => (3, 4, &[1, 2]),
                "s" => (7, 8, &[1, 6]),
                "pl" => (4, 5, &[1, 2, 3]),
                "pc" => (2, 3, &[1]),
                _ => return (command.to_string(), Vec::new()),
            };
            let m: Vec<f64> = serde_json::from_value(command[affine_at].clone()).expect("affine");
            let shape = &command[shape_at];
            let kind = shape[0].as_str().expect("shape");
            let mut values = Vec::new();
            let mut push = |x: f64, y: f64| values.extend([m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]]);
            let number = |value: &serde_json::Value| value.as_f64().expect("number");
            match kind {
                "p" => {
                    let verbs = shape[1].as_array().expect("verbs");
                    let mut at = 0;
                    while at < verbs.len() {
                        let points = match verbs[at].as_u64().expect("verb") {
                            0 | 1 => 1,
                            2 => 2,
                            3 => 3,
                            _ => 0,
                        };
                        for point in 0..points {
                            push(number(&verbs[at + 1 + point * 2]), number(&verbs[at + 2 + point * 2]));
                        }
                        at += 1 + points * 2;
                    }
                }
                "ci" => {
                    push(number(&shape[1]), number(&shape[2]));
                    values.push(number(&shape[3]) * m[0]);
                }
                other => panic!("overlay scenes hold no {other} shape"),
            }
            let styles: Vec<String> = style.iter().map(|at| command[*at].to_string()).collect();
            (format!("{tag} {kind} {}", styles.join(" ")), values)
        })
        .collect()
}

fn assert_same_drawing(cached: &super::canvas::Scene, fresh: &super::canvas::Scene) {
    let (cached, fresh) = (baked_commands(cached), baked_commands(fresh));
    assert_eq!(cached.len(), fresh.len());
    for (index, ((tag, values), (expected_tag, expected))) in cached.iter().zip(&fresh).enumerate() {
        assert_eq!(tag, expected_tag, "command {index}");
        assert_eq!(values.len(), expected.len(), "command {index}");
        assert!(values.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-3), "command {index}: {values:?} != {expected:?}");
    }
}

#[test]
fn overlay_scene_translated_on_pan_draws_like_a_fresh_one() {
    canvas::testkit::install_repository_assets();
    let mut host = seeded_host(120);
    host.sync_interaction("pin", &["f00000".to_string()], Some("f00001"));
    let _ = host.build_vector_scene();
    for step in 1..=3 {
        host.set_camera(0.047 + 0.004 * f64::from(step), -0.29 - 0.003 * f64::from(step), 3000.0);
        let cached = host.build_vector_scene();
        let mut fresh = picking_host();
        fresh.sync_map_json(&seeded_overlay_json(&picking_host(), 120)).expect("sync");
        fresh.sync_interaction("pin", &["f00000".to_string()], Some("f00001"));
        fresh.set_camera(host.camera.x, host.camera.y, host.camera.zoom);
        assert_same_drawing(&cached, &fresh.build_vector_scene());
    }
    assert_eq!(host.overlay_scene_rebuild_count.get(), 1, "pans must reuse the overlay scene");
}

#[test]
fn overlay_scene_rebuilds_only_when_its_inputs_change() {
    let mut host = overlay_host();
    host.sync_map_json(ZURICH_PIN_AND_PATH).expect("sync");
    let rebuilds = |host: &super::MapHost| {
        let _ = host.build_vector_scene();
        host.overlay_scene_rebuild_count.get()
    };
    assert_eq!(rebuilds(&host), 1);
    host.sync_interaction("pin", &[], None);
    assert_eq!(rebuilds(&host), 1, "unchanged marks keep the scene");
    host.sync_interaction("pin", &["zurich".to_string()], None);
    assert_eq!(rebuilds(&host), 2);
    host.sync_interaction("pin", &["zurich".to_string()], Some("zurich"));
    assert_eq!(rebuilds(&host), 3);
    host.sync_map_json(ZURICH_PIN).expect("sync");
    assert_eq!(rebuilds(&host), 4);
    host.set_layer_visibility_from_json(r#"{"pins":false}"#).expect("visibility");
    assert_eq!(rebuilds(&host), 5);
    host.set_camera(host.camera.x, host.camera.y, host.camera.zoom * 1.5);
    assert_eq!(rebuilds(&host), 6);
}

fn timed(label: &str, runs: u32, mut run: impl FnMut(u32)) {
    let started = std::time::Instant::now();
    for index in 0..runs {
        run(index);
    }
    println!("{label}: {:.3} ms per call", started.elapsed().as_secs_f64() * 1000.0 / f64::from(runs));
}

#[test]
#[ignore = "timing report"]
fn overlay_timing_on_ten_thousand_features() {
    canvas::testkit::install_repository_assets();
    let mut host = seeded_host(10_000);
    let _ = host.hit_test_feature_json(0.0, 0.0);
    let point = |index: u32| (f64::from(index * 37 % 800), f64::from(index * 53 % 600));
    let lasso = seeded_lasso(&mut 5_u64);
    let lasso_json = serde_json::json!(lasso).to_string();
    timed("hover brute force", 20, |i| drop(std::hint::black_box(brute_hit(&host, point(i).0, point(i).1))));
    timed("hover indexed", 20, |i| drop(std::hint::black_box(host.hit_test_feature_json(point(i).0, point(i).1))));
    timed("marquee brute force", 10, |_| drop(std::hint::black_box(brute_rect(&host, [200.0, 150.0], [360.0, 270.0], true))));
    timed("marquee indexed", 10, |_| drop(std::hint::black_box(host.features_in_rect_json(200.0, 150.0, 360.0, 270.0, true))));
    timed("lasso brute force", 10, |_| drop(std::hint::black_box(brute_lasso(&host, &lasso, true))));
    timed("lasso indexed", 10, |_| drop(std::hint::black_box(host.features_in_polygon_json(&lasso_json, true))));
    timed("overlay frame rebuilt", 5, |i| {
        host.set_camera(0.047, -0.29, 3000.0 + f64::from(i + 1));
        drop(std::hint::black_box(host.build_vector_scene()));
    });
    timed("overlay frame panned from cache", 20, |i| {
        host.set_camera(0.047 + f64::from(i) * 0.000_5, -0.29, host.camera.zoom);
        drop(std::hint::black_box(host.build_vector_scene()));
    });
}
