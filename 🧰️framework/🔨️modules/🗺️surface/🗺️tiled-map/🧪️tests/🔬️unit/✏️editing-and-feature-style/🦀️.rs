/// ✏️ Map tools, measures, map texts and per-feature style, replayed from the shared JSON fixtures.

fn editing_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/✏️map-editing/🔣️.json")).expect("map editing fixture")
}

fn measure_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📏️map-measures/🔣️.json")).expect("map measures fixture")
}

/// 🔭️ The fixture's linear screen space with its static overlays.
struct FixtureView<'a> {
    scale: f64,
    centre: [f64; 2],
    overlays: &'a serde_json::Value,
    selected: &'a serde_json::Value,
}

impl FixtureView<'_> {
    fn features(&self, layer: &str) -> Vec<super::MapOverlayFeature> {
        self.overlays.get(layer).map(|rows| serde_json::from_value(rows.clone()).expect("features")).unwrap_or_default()
    }
}

impl super::MapEditView for FixtureView<'_> {
    fn screen(&self, [lon, lat]: [f64; 2]) -> [f64; 2] {
        [lon * self.scale, -lat * self.scale]
    }

    fn place(&self, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
        Some([x / self.scale, -y / self.scale])
    }

    fn centre(&self) -> [f64; 2] {
        self.centre
    }

    fn collection(&self, geometry: super::MapOverlayGeometry) -> Option<String> {
        Some(match geometry {
            super::MapOverlayGeometry::Point => "positions",
            super::MapOverlayGeometry::Line => "routes",
            super::MapOverlayGeometry::Area => "regions",
        }
        .to_string())
    }

    fn targets(&self) -> Vec<super::MapEditTarget> {
        let selected: Vec<String> = serde_json::from_value(self.selected.clone()).expect("selected");
        ["routes", "regions"]
            .into_iter()
            .flat_map(|layer| self.features(layer).into_iter().map(move |feature| (layer, feature)))
            .filter(|(_, feature)| selected.contains(&feature.id))
            .map(|(layer, feature)| super::MapEditTarget { collection: layer.to_string(), label: feature.id.clone(), feature_id: feature.id, points: feature.coordinates, holes: feature.holes, closed: layer == "regions" })
            .collect()
    }

    fn snap(&self, at: [f64; 2], except: Option<&super::MapHandle>) -> Option<[f64; 2]> {
        ["positions", "routes", "regions"]
            .into_iter()
            .flat_map(|layer| self.features(layer))
            .flat_map(|feature| std::iter::once(&feature.coordinates).chain(&feature.holes).enumerate().flat_map(|(ring, vertices)| vertices.iter().copied().enumerate().map(move |(index, place)| (ring, index, place))).map(|(ring, index, place)| (feature.id.clone(), ring, index, place)).collect::<Vec<_>>())
            .filter(|(id, ring, index, _)| !except.is_some_and(|handle| !handle.midpoint && handle.ring == *ring && handle.index == *index && &handle.feature_id == id))
            .map(|(_, _, _, place)| {
                let screen = self.screen(place);
                ((screen[0] - at[0]).hypot(screen[1] - at[1]), place)
            })
            .filter(|(distance, _)| *distance <= super::MAP_SNAP_PX)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, place)| place)
    }
}

fn fixture_inputs(event: &serde_json::Value) -> Vec<super::MapEditInput> {
    let at = [event["x"].as_f64().unwrap_or(0.0), event["y"].as_f64().unwrap_or(0.0)];
    let alt = event["alt"] == true;
    let time_ms = event["t"].as_f64().unwrap_or(0.0);
    match event["type"].as_str().expect("type") {
        "move" => vec![super::MapEditInput::Move { at, alt }],
        "down" => vec![super::MapEditInput::Down { at, alt }],
        "up" => vec![super::MapEditInput::Up { at, alt, time_ms }],
        "click" => vec![super::MapEditInput::Down { at, alt }, super::MapEditInput::Up { at, alt, time_ms }],
        "key" => vec![super::MapEditInput::Key { key: super::MapEditKey::parse(event["key"].as_str().expect("key")).expect("known key"), shift: event["shift"] == true }],
        other => panic!("unknown event {other}"),
    }
}

/// 🟰️ Equal JSON, numbers within a rounding step.
fn same_json(actual: &serde_json::Value, expected: &serde_json::Value) -> bool {
    match (actual, expected) {
        (serde_json::Value::Array(a), serde_json::Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_json(a, b)),
        (serde_json::Value::Object(a), serde_json::Value::Object(b)) => a.len() == b.len() && a.iter().all(|(key, a)| b.get(key).is_some_and(|b| same_json(a, b))),
        (a, b) => match (a.as_f64(), b.as_f64()) {
            (Some(a), Some(b)) => (a - b).abs() < 1e-6,
            _ => a == b,
        },
    }
}

#[test]
fn map_tools_dispatch_the_fixture_commands() {
    let fixture = editing_fixture();
    let scale = fixture["pixelsPerDegree"].as_f64().expect("scale");
    let centre: [f64; 2] = serde_json::from_value(fixture["centre"].clone()).expect("centre");
    for case in fixture["cases"].as_array().expect("cases") {
        let view = FixtureView { scale, centre, overlays: &case["overlays"], selected: &case["selected"] };
        let mut session = super::MapEditSession::default();
        session.set_editing(super::MapEditing { tool: case["tool"].as_str().expect("tool").to_string(), snap: case["snap"] == true });
        let mut commands = Vec::new();
        for event in case["events"].as_array().expect("events") {
            for input in fixture_inputs(event) {
                if let Some(command) = session.apply(input, &view).command {
                    let mut args = command.args;
                    if let Some(text) = args.get("coordinates").and_then(serde_json::Value::as_str) {
                        let places: serde_json::Value = serde_json::from_str(text).expect("coordinates");
                        args.insert("coordinates".into(), places);
                    }
                    commands.push(serde_json::json!({ "name": command.name, "args": args }));
                }
            }
        }
        assert!(same_json(&serde_json::Value::Array(commands.clone()), &case["commands"]), "{}: {commands:?}", case["name"]);
    }
}

#[test]
fn map_measures_match_the_fixture() {
    let fixture = measure_fixture();
    let tolerance = fixture["relativeTolerance"].as_f64().expect("tolerance");
    let close = |actual: f64, expected: f64| assert!((actual - expected).abs() <= expected.abs() * tolerance, "{actual} != {expected}");
    for case in fixture["lengths"].as_array().expect("lengths") {
        let points: Vec<[f64; 2]> = serde_json::from_value(case["points"].clone()).expect("points");
        close(super::map_path_length_metres(&points), case["metres"].as_f64().expect("metres"));
    }
    for case in fixture["areas"].as_array().expect("areas") {
        let ring: Vec<[f64; 2]> = serde_json::from_value(case["ring"].clone()).expect("ring");
        close(super::map_ring_area_square_metres(&ring), case["squareMetres"].as_f64().expect("area"));
    }
    for case in fixture["scaleBars"].as_array().expect("scale bars") {
        let (metres, pixels) = super::map_scale_bar(case["metresPerPixel"].as_f64().expect("mpp"), case["maxPixels"].as_f64().expect("max")).expect("bar");
        close(metres, case["metres"].as_f64().expect("metres"));
        close(pixels, case["pixels"].as_f64().expect("pixels"));
        assert_eq!(super::map_scale_text(metres, false), case["en"].as_str().expect("en"));
        assert_eq!(super::map_scale_text(metres, true), case["de"].as_str().unwrap_or_else(|| case["en"].as_str().expect("en")));
    }
    for (language, german) in [("en", false), ("de", true)] {
        for case in fixture["lengthTexts"].as_array().expect("length texts") {
            assert_eq!(super::map_length_text(case["metres"].as_f64().expect("metres"), german), case[language].as_str().expect("text"));
        }
        for case in fixture["areaTexts"].as_array().expect("area texts") {
            assert_eq!(super::map_area_text(case["squareMetres"].as_f64().expect("area"), german), case[language].as_str().expect("text"));
        }
        for case in fixture["legend"].as_array().expect("legend") {
            let geometry = match case["geometry"].as_str().expect("geometry") {
                "point" => super::MapOverlayGeometry::Point,
                "line" => super::MapOverlayGeometry::Line,
                _ => super::MapOverlayGeometry::Area,
            };
            assert_eq!(super::map_legend_text(geometry, german), case[language].as_str().expect("text"));
        }
        for case in fixture["handleNames"].as_array().expect("handle names") {
            let index = usize::try_from(case["index"].as_u64().expect("index")).expect("index");
            let handle = super::MapHandle { collection: "routes".into(), feature_id: "r".into(), label: case["label"].as_str().expect("label").into(), ring: usize::try_from(case["ring"].as_u64().unwrap_or(0)).expect("ring"), index, midpoint: case["midpoint"] == true, at: [0.0, 0.0] };
            assert_eq!(handle.name(german), case[language].as_str().expect("text"));
        }
    }
    for case in fixture["readouts"].as_array().expect("readouts") {
        let place: [f64; 2] = serde_json::from_value(case["lonLat"].clone()).expect("place");
        for (language, german) in [("en", false), ("de", true)] {
            assert_eq!(super::map_coordinate_text(place, german), case[language].as_str().expect("text"));
        }
    }
}

#[test]
fn map_credits_match_the_react_attribution_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/🧾️attribution/🔣️.json")).expect("attribution fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let credits: Vec<serde_json::Value> = super::map_credits(case["renderMode"].as_str().expect("mode"), case["locale"] == "de").into_iter().map(|(text, url)| serde_json::json!([text, url])).collect();
        assert_eq!(serde_json::Value::Array(credits), case["links"]);
    }
}

#[test]
fn feature_colour_and_opacity_paint_over_the_theme() {
    let feature: super::MapOverlayFeature = serde_json::from_value(serde_json::json!({ "id": "a", "coordinates": [], "color": "#ff8000", "opacity": 0.5 })).expect("feature");
    let themed = super::Color::from_rgba8(10, 20, 30, 200);
    let paint = super::feature_paint(&feature, themed, false).to_rgba8();
    assert_eq!((paint.r, paint.g, paint.b, paint.a), (255, 128, 0, 128));
    assert_eq!(super::feature_paint(&feature, themed, true).to_rgba8().a, 100);
    let plain: super::MapOverlayFeature = serde_json::from_value(serde_json::json!({ "id": "b", "coordinates": [], "color": "red" })).expect("feature");
    assert_eq!(super::feature_paint(&plain, themed, false).to_rgba8().a, 200);
}

#[test]
fn editing_only_descriptor_changes_keep_the_overlay_scene() {
    let mut host = overlay_host();
    host.sync_map_json(ZURICH_PIN).expect("sync");
    let _ = host.build_vector_scene();
    let with_tool = format!(r#"{{"editing":{{"tool":"measure"}},{}"#, &ZURICH_PIN[1..]);
    host.sync_map_json(&with_tool).expect("sync");
    let _ = host.build_vector_scene();
    assert_eq!(host.overlay_scene_rebuild_count.get(), 1);
    assert_eq!(host.edit_session().tool(), super::MapTool::Measure);
}
