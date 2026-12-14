use super::CanvasLayer;

#[derive(Debug, Default, PartialEq, serde::Deserialize, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
enum FixtureFace {
    #[default]
    Anta,
}

#[derive(serde::Deserialize)]
struct Fixture {
    layers: serde_json::Value,
    ids: Vec<String>,
    invalid: Vec<serde_json::Value>,
}

#[test]
fn shared_layer_wire_matches_neutral_records() {
    let source = include_str!("🔣️layer-wire.json");
    let fixture: Fixture = serde_json::from_str(source).unwrap();
    let layers: Vec<CanvasLayer<FixtureFace>> = serde_json::from_value(fixture.layers).unwrap();
    assert_eq!(layers.iter().map(|layer| &layer.id).collect::<Vec<_>>(), fixture.ids.iter().collect::<Vec<_>>());
    assert_eq!(layers[0].role.as_deref(), Some("meta"));
    assert_eq!(layers[0].utility.as_deref(), Some("select"));
    let gumball = layers[0].gumball.as_ref().unwrap();
    assert_eq!(gumball.pivot_layer, [1.25, 2.5]);
    assert_eq!(gumball.selection_ids, ["art", "image"]);
    assert_eq!(gumball.gesture_actions.as_ref().unwrap().abort, "abortSelection");
    assert_eq!(gumball.model_to_layer.unwrap().offset, [-4.0, 5.0]);
    assert_eq!(layers[0].rotation, 0.0);
    let path = &layers[1];
    let segments = path.segments.as_ref().unwrap();
    assert_eq!(segments[1].to, Some([9.0, 10.0]));
    assert_eq!(segments[1].large_arc, Some(true));
    assert_eq!(path.stroke.as_ref().unwrap().screen_space, true);
    assert_eq!(path.clip_paths.as_ref().unwrap()[0].fill_rule.as_deref(), Some("evenodd"));
    assert_eq!(layers[2].image.as_ref().unwrap().asset_id.as_deref(), Some("owned"));
    assert_eq!(layers[2].document_original.as_ref().unwrap().link_id, "original");
    assert_eq!(layers[3].text.as_ref().unwrap().font_family, FixtureFace::Anta);
    for invalid in fixture.invalid {
        assert!(serde_json::from_value::<Vec<CanvasLayer<FixtureFace>>>(invalid).is_err());
    }
}

#[test]
fn shared_layer_wire_retires_nested_owners_without_path_scan() {
    use protocol::value::retirement::RetireOwned;
    let fixture: Fixture = serde_json::from_str(include_str!("🔣️layer-wire.json")).unwrap();
    let layers: Vec<CanvasLayer<FixtureFace>> = serde_json::from_value(fixture.layers).unwrap();
    assert!(CanvasLayer::<FixtureFace>::retirement_always_ready());
    assert!(Vec::<CanvasLayer<FixtureFace>>::retirement_always_ready());
    assert!(layers.retirement_ready());
    assert!(Vec::<CanvasLayer<FixtureFace>>::controlled_retirement_supported());
    let quoted = layers.retirement_cold_bytes().unwrap();
    assert!(quoted > 0);
    assert_eq!(layers.retirement_cold_release().ok(), Some(quoted));
}

#[test]
fn shared_layer_wire_checks_a_stateful_face() {
    use protocol::value::retirement::RetireOwned;
    #[derive(Debug, Default, serde::Deserialize)]
    #[serde(transparent)]
    struct ReadyFace(bool);
    impl RetireOwned for ReadyFace {
        type RetirementCursor = <bool as RetireOwned>::RetirementCursor;
        fn retirement_ready(&self) -> bool { self.0 }
        fn retirement_seed(self) -> Self::RetirementCursor { self.0.retirement_seed() }
        fn controlled_retirement_supported() -> bool { true }
    }
    let fixture: Fixture = serde_json::from_str(include_str!("🔣️layer-wire.json")).unwrap();
    let mut records = fixture.layers;
    records[3]["text"]["fontFamily"] = serde_json::Value::Bool(false);
    let layers: Vec<CanvasLayer<ReadyFace>> = serde_json::from_value(records.clone()).unwrap();
    assert!(!CanvasLayer::<ReadyFace>::retirement_always_ready());
    assert!(!layers.retirement_ready());
    records[3]["text"]["fontFamily"] = serde_json::Value::Bool(true);
    let layers: Vec<CanvasLayer<ReadyFace>> = serde_json::from_value(records).unwrap();
    assert!(layers.retirement_ready());
}
