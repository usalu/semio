use semio_acoustic_simulation::*;
use serde_json::Value;

fn near(a: f64, b: f64) { assert!((a-b).abs() < 1e-10, "{a} != {b}"); }
fn position(v: &Value) -> Position { Position { x: v["x"].as_f64().unwrap(), y: v["y"].as_f64().unwrap(), z: v["z"].as_f64().unwrap() } }
#[test]
fn shared_scene_fixture() {
    let v: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🎛️apps/acoustic/scene.fixture.json"))).unwrap();
    let scene = &v["scene"];
    let room = &scene["room"];
    let source = &scene["sources"][0];
    let mut boundaries = [[0.0; 6]; 6];
    for (i, name) in BOUNDARIES.iter().enumerate() { for j in 0..6 { boundaries[i][j] = room["boundaries"][*name][j].as_f64().unwrap(); } }
    let input = Scene {
        room: Room { width: room["width"].as_f64().unwrap(), depth: room["depth"].as_f64().unwrap(), height: room["height"].as_f64().unwrap(), temperature: room["temperature"].as_f64().unwrap(), relative_humidity: room["relativeHumidity"].as_f64().unwrap(), air_absorption: room["airAbsorption"].as_bool().unwrap(), boundaries },
        sources: vec![Source {
            id: source["id"].as_str().unwrap().into(), position: position(&source["position"]),
            power: source["power"].as_f64().unwrap(), heading: source["heading"].as_f64().unwrap(),
            directivity: match source["directivity"].as_str().unwrap() {
                "omni" => Directivity::Omni,
                "cardioid" => Directivity::Cardioid,
                _ => panic!("unexpected fixture source directivity"),
            },
        }],
        receivers: vec![Receiver { id: "r".into(), position: position(&scene["receivers"][0]["position"]), heading:scene["receivers"][0]["heading"].as_f64().unwrap() }],
    };
    let result = simulate(&input).unwrap();
    let expected = &v["expected"];
    near(result.volume, expected["volume"].as_f64().unwrap());
    near(result.surface_area, expected["surfaceArea"].as_f64().unwrap());
    for band in result.bands { near(band.absorption_area, expected["absorptionArea"].as_f64().unwrap()); near(band.rt60.unwrap(), expected["rt60"].as_f64().unwrap()); }
    let pair = &result.pairs[0];
    near(pair.distance, expected["directDistance"].as_f64().unwrap());
    for (name, field) in [("left","leftDistance"),("right","rightDistance"),("front","frontDistance"),("floor","floorDistance")] {
        let path = pair.reflections.iter().find(|p| p.order == 1 && p.boundaries[0] == name).unwrap();
        near(path.distance, expected[field].as_f64().unwrap());
        near(path.energy, 0.8/(4.0*std::f64::consts::PI*path.distance.powi(2)));
    }
    let a = expected["absorptionArea"].as_f64().unwrap();
    near(pair.late[0].energy, (1.0-a/result.surface_area)/(std::f64::consts::PI*a));
    assert!(pair.clarity50.is_some());
}
#[test]
fn validation_and_pairs() {
    let mut s = default_scene();
    s.sources.push(Source { id: "other".into(), position: Position { x: 3.0, y: 3.0, z: 1.0 }, power: 2.0, ..s.sources[0].clone() });
    assert_eq!(simulate(&s).unwrap().pairs.len(), 2);
    s.room.boundaries = [[0.0; 6]; 6];
    assert!(simulate(&s).unwrap().pairs[0].clarity50.is_none());
    s.receivers[0].position.x = 100.0;
    assert!(simulate(&s).is_err());
}

#[test]
fn band_metrics_and_lossless_cases() {
    let mut scene = default_scene();
    scene.room.boundaries[0] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6];
    let result = simulate(&scene).unwrap();
    let pair = &result.pairs[0];
    for (i, band) in pair.metrics_by_band.iter().enumerate() {
        let direct = pair.direct.bands[i];
        let reverberant = pair.reflections.iter().map(|p| p.bands[i]).sum::<f64>() + pair.late[i].energy;
        let early = std::iter::once(&pair.direct).chain(pair.reflections.iter()).filter(|p| p.delay <= pair.direct.delay + 0.05).map(|p| p.bands[i]).sum::<f64>();
        near(band.definition50.unwrap(), early / (direct + reverberant));
        near(band.direct_to_reverberant.unwrap(), 10.0 * (direct / reverberant).log10());
    }
    for boundary in &mut scene.room.boundaries { boundary[0] = 0.0; }
    let lossless = simulate(&scene).unwrap();
    assert!(lossless.pairs[0].definition50.is_none());
    assert!(lossless.pairs[0].metrics_by_band[0].definition50.is_none());
    assert!(lossless.pairs[0].metrics_by_band[1].definition50.is_some());
    scene.room.boundaries = [[1.0; 6]; 6];
    let absorbed = simulate(&scene).unwrap();
    assert_eq!(absorbed.pairs[0].definition50, Some(1.0));
    assert!(absorbed.pairs[0].direct_to_reverberant.is_none());
}

#[test]
fn second_order_paths_match_fixture_and_reciprocity() {
    let v: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🎛️apps/acoustic/scene.fixture.json"))).unwrap();
    let mut scene = default_scene();
    scene.receivers[0].position = Position { x: 4.0, y: 4.0, z: 1.5 };
    let forward = simulate(&scene).unwrap();
    let pair = &forward.pairs[0];
    let path = pair.reflections.iter().find(|p| p.boundaries == ["left","right"]).unwrap();
    near(path.distance, v["expected"]["secondOrder"]["distance"].as_f64().unwrap());
    near(path.energy, 0.64/(4.0*std::f64::consts::PI*path.distance.powi(2)));
    for (i,p) in path.points.iter().enumerate() {
        let expected = position(&v["expected"]["secondOrder"]["points"][i]);
        near(p.x, expected.x); near(p.y, expected.y); near(p.z, expected.z);
    }
    assert!(pair.reflections.windows(2).all(|p| p[0].delay <= p[1].delay));
    let source = scene.sources[0].position;
    scene.sources[0].position = scene.receivers[0].position;
    scene.receivers[0].position = source;
    let reverse = simulate(&scene).unwrap();
    for p in pair.reflections.iter().filter(|p| p.order == 2) {
        let mut sequence = p.boundaries.clone(); sequence.reverse();
        let q = reverse.pairs[0].reflections.iter().find(|q| q.boundaries == sequence).unwrap();
        near(p.distance, q.distance); near(p.energy, q.energy);
        for i in 0..2 {
            near(p.points[i].x, q.points[1-i].x);
            near(p.points[i].y, q.points[1-i].y);
            near(p.points[i].z, q.points[1-i].z);
        }
    }
}

#[test]
fn exponential_decay_and_invalid_crossings() {
    let point = Position { x: 0.0, y: 0.0, z: 0.0 };
    let direct = Path { order: 0, points: vec![], boundaries: vec![], distance: 0.0, delay: 0.0, direction: point, energy: 0.0, bands: [0.0; 6] };
    let mut tails = std::array::from_fn(|_| Tail { start: 0.0, rt60: Some(2.0), energy: 1.0 });
    for band in [None, Some(0), Some(5)] {
        let decay = estimate_decay(&direct, &[], &tails, band);
        near(decay.edt.unwrap(), 2.0); near(decay.t20.unwrap(), 2.0); near(decay.t30.unwrap(), 2.0);
    }
    tails[0].rt60 = None;
    assert!(estimate_decay(&direct, &[], &tails, None).edt.is_none());
    assert!(estimate_decay(&direct, &[], &tails, Some(0)).t20.is_none());
    assert!(estimate_decay(&direct, &[], &tails, Some(1)).t30.is_some());
    let impulse = Path { bands: [1.0;6], ..direct };
    let zero = std::array::from_fn(|_| Tail { start:0.0, rt60:Some(1.0), energy:0.0 });
    assert!(estimate_decay(&impulse, &[], &zero, None).edt.is_none());
}

#[test]
fn coverage_rows_use_cell_centres_and_selected_source() {
    let mut scene = default_scene();
    let grid = CoverageGrid { height:1.5, columns:2, rows:2 };
    let cells = coverage_row(&scene, "source-1", &grid, 0).unwrap();
    near(cells[0].x, 2.5); near(cells[0].y, 2.0);
    near(cells[1].x, 7.5); near(cells[1].y, 2.0);
    for cell in &cells {
        let distance = ((cell.x-2.0).powi(2)+(cell.y-4.0).powi(2)).sqrt();
        near(cell.relative_direct_level.unwrap(), 10.0*(1.0/distance.powi(2)).log10());
        let mut input = scene.clone();
        input.receivers = vec![Receiver { id:"coverage".into(), position:Position{x:cell.x,y:cell.y,z:grid.height}, heading:0.0 }];
        let result = simulate(&input).unwrap();
        near(cell.direct_to_reverberant.unwrap(), result.pairs[0].direct_to_reverberant.unwrap());
        near(cell.clarity50.unwrap(), result.pairs[0].clarity50.unwrap());
    }
    scene.sources[0].position = Position {x:5.0,y:4.0,z:1.5};
    let center = coverage_row(&scene,"source-1",&CoverageGrid{height:1.5,columns:1,rows:1},0).unwrap();
    assert!(center[0].relative_direct_level.is_none());
    assert!(coverage_row(&scene,"missing",&grid,0).is_err());
    assert!(coverage_row(&scene,"source-1",&grid,2).is_err());
}

#[test]
fn temperature_changes_speed_and_reverberation() {
    let mut scene = default_scene();
    let baseline = simulate(&scene).unwrap();
    near(baseline.speed_of_sound,343.0);
    for temperature in [-20.0,50.0] {
        scene.room.temperature = temperature;
        let changed = simulate(&scene).unwrap();
        let expected = 343.0*((temperature+273.15)/293.15_f64).sqrt();
        near(changed.speed_of_sound,expected);
        near(changed.pairs[0].direct.delay,changed.pairs[0].distance/expected);
        near(changed.bands[0].rt60.unwrap(),baseline.bands[0].rt60.unwrap()*343.0/expected);
    }
    scene.room.temperature=51.0;
    assert!(simulate(&scene).is_err());
}

#[test]
fn first_order_geometry_fixture_and_reciprocity() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🎛️apps/acoustic/geometry.fixture.json"))).unwrap();
    for item in fixture["cases"].as_array().unwrap() {
        let mut scene = default_scene();
        scene.sources[0].position = position(&item["source"]);
        scene.receivers[0].position = position(&item["receiver"]);
        let boundary = item["boundary"].as_str().unwrap();
        let included = item["included"].as_bool().unwrap();
        for _ in 0..2 {
            let pair = simulate(&scene).unwrap().pairs.remove(0);
            assert_eq!(pair.reflections.iter().any(|path| path.order == 1 && path.boundaries[0] == boundary), included, "{}",item["name"]);
            std::mem::swap(&mut scene.sources[0].position, &mut scene.receivers[0].position);
        }
    }
}
