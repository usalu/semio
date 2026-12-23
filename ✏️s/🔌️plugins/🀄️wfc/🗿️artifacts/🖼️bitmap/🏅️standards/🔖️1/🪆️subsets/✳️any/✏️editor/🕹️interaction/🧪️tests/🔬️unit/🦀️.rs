use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🖱️hand-selection/🔣️.json")).expect("hand selection vectors")
}

fn snapshot() -> BitmapSnapshot {
    let mut snapshot = BitmapSnapshot::reference_scene();
    snapshot.output.width = fixture()["output"]["width"].as_u64().unwrap() as u32;
    snapshot.output.height = fixture()["output"]["height"].as_u64().unwrap() as u32;
    snapshot
}

fn pair(value: &serde_json::Value) -> (u32, u32) {
    (value[0].as_u64().unwrap() as u32, value[1].as_u64().unwrap() as u32)
}

fn ids(value: &serde_json::Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|cell| pixel_id(pair(cell).0, pair(cell).1)).collect()
}

#[test]
fn a_release_selects_the_cells_between_press_and_release() {
    for case in fixture()["marquee"].as_array().unwrap() {
        let number = |name: &str, index: usize| case[name][index].as_f64().unwrap();
        let release = (number("release", 0), number("release", 1));
        let zoom = case["zoom"].as_f64().unwrap();
        let press = (release.0 + number("pressDelta", 0) / zoom, release.1 + number("pressDelta", 1) / zoom);
        let cells = rectangle((press.0.floor() as i64, press.1.floor() as i64), (release.0.floor() as i64, release.1.floor() as i64), 4, 3);
        assert_eq!(cells.into_iter().map(|(x, y)| pixel_id(x, y)).collect::<Vec<_>>(), ids(&case["cells"]), "{}", case["id"]);
        let merge = merge_of(case["shift"].as_bool().unwrap(), case["toggle"].as_bool().unwrap());
        let expected = match case["merge"].as_str().unwrap() {
            "additive" => MergeMode::Additive,
            "subtractive" => MergeMode::Subtractive,
            "invertive" => MergeMode::Invertive,
            _ => MergeMode::Replace,
        };
        assert_eq!(merge, expected, "{}", case["id"]);
    }
}

#[test]
fn an_arrow_step_moves_or_extends_from_the_anchor() {
    for case in fixture()["step"].as_array().unwrap() {
        let selected = ids(&case["selected"]);
        let selection = (!selected.is_empty()).then(|| DomainSelection { anchor_id: (!case["anchor"].is_null()).then(|| pixel_id(pair(&case["anchor"]).0, pair(&case["anchor"]).1)), granularity: GRANULARITY_PIXEL.into(), ids: selected });
        let (dx, dy) = (case["delta"][0].as_i64().unwrap(), case["delta"][1].as_i64().unwrap());
        let mut got = step(&snapshot(), selection.as_ref(), dx, dy, case["extend"].as_bool().unwrap());
        let mut expected = ids(&case["cells"]);
        got.sort();
        expected.sort();
        assert_eq!(got, expected, "{}", case["id"]);
    }
}

#[test]
fn ids_of_the_three_granularities_never_collide() {
    assert_eq!(parse_pixel(&pixel_id(2, 3)).map(|cell| (cell.x, cell.y)), Some((2, 3)));
    assert_eq!(parse_sample(&sample_id(2, 3)), Some((2, 3)));
    assert_eq!(parse_color(&color_id(4)), Some(4));
    assert!(parse_pixel(&sample_id(2, 3)).is_none() && parse_pixel(&color_id(4)).is_none() && parse_sample(&pixel_id(2, 3)).is_none());
}
