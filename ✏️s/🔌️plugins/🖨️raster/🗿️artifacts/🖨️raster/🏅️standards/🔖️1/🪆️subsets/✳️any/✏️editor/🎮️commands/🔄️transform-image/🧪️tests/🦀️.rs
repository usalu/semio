//! 🧪️ Laws of the raster grid change: a rotation, resize or crop is ONE edit holding ONE `transform-image` leaf on the
//! layer's pixels; a change the layer, the session or the leaf cannot take leaves zero trace.

use semio_s_artifact_raster_raster_editor::config::RasterConfig;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView};
use semio_s_artifact_raster_raster_editor::commands::transform_image::*;
use semio_plugin::HistoryView;

fn document(locked: bool) -> RasterSnapshot {
    let identity = r#"{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0}"#;
    semio_framework_pack_json::from_json_str(&format!(
        r#"{{"schema":"s.raster.raster","id":"grid","title":"Grid","canvas":{{"x":-256.0,"y":-256.0,"width":512,"height":512}},"layers":[{{"kind":"pixel","id":"ink","name":"Ink","visible":true,"opacity":1.0,"blendMode":"normal","transform":{identity},"mask":null,"width":4,"height":3,"imageKey":null,"locked":{locked}}}]}}"#
    ), semio_framework_pack_json::JsonMemberPolicy::Reject)
    .expect("the grid document decodes")
}

fn change(operation: &str, x: u32, y: u32, width: u32, height: u32, bilinear: bool) -> TransformImage {
    TransformImage { layer_id: "ink".into(), operation: operation.into(), x, y, width, height, bilinear, press: None }
}

fn retire(snapshot: RasterSnapshot) {
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}

#[test]
fn a_grid_change_is_one_leaf_naming_the_operation_and_its_extent() {
    let document = document(false);
    for payload in [change("rotateClockwise", 0, 0, 0, 0, false), change("resize", 0, 0, 8, 6, true), change("crop", 1, 1, 2, 2, false)] {
        let RasterMutation::TransformImage(leaf) = transform_image_leaf(&payload, &document, &RasterConfig::default()).expect("the grid change builds") else { panic!("an image transform") };
        assert_eq!((leaf.layer_id.as_str(), leaf.operation.as_str(), leaf.x, leaf.y, leaf.width, leaf.height, leaf.bilinear), ("ink", payload.operation.as_str(), payload.x, payload.y, payload.width, payload.height, payload.bilinear));
    }
    retire(document);
}

#[test]
fn a_grid_change_the_layer_the_session_or_the_leaf_cannot_take_is_refused() {
    for (case, document, payload) in [
        ("locked", document(true), change("rotateClockwise", 0, 0, 0, 0, false)),
        ("missing", document(false), TransformImage { layer_id: "ghost".into(), ..change("rotateClockwise", 0, 0, 0, 0, false) }),
        ("unknown operation", document(false), change("shear", 0, 0, 0, 0, false)),
        ("empty resize", document(false), change("resize", 0, 0, 0, 6, false)),
        ("oversized crop", document(false), change("crop", 0, 0, 16_385, 2, false)),
        ("turn with an extent", document(false), change("rotateCounterclockwise", 0, 0, 2, 2, false)),
        ("resize with an origin", document(false), change("resize", 1, 0, 2, 2, false)),
        ("sampled crop", document(false), change("crop", 0, 0, 2, 2, true)),
    ] {
        assert!(transform_image_leaf(&payload, &document, &RasterConfig::default()).is_err(), "{case} must be refused");
        retire(document);
    }
    let document = document(false);
    let masking = RasterConfig { paint_target: "mask".into(), ..RasterConfig::default() };
    assert!(transform_image_leaf(&change("rotateClockwise", 0, 0, 0, 0, false), &document, &masking).is_err(), "a session painting the mask is refused");
    retire(document);
}

#[test]
fn the_handler_publishes_one_plain_edit() {
    let document = document(false);
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let session = RasterConfig::default();
    let cfg = ConfigView { snapshot: &session, window: None };
    let emit = handle(&change("rotateClockwise", 0, 0, 0, 0, false), &doc, &cfg).expect("the grid change publishes");
    assert_eq!(emit.artifact_mutations.len(), 1);
    assert!(matches!(emit.artifact_mutations[0], RasterMutation::TransformImage(_)));
    assert!(handle(&change("shear", 0, 0, 0, 0, false), &doc, &cfg).is_err(), "a refused grid change publishes nothing");
    retire(document);
}

#[test]
fn selection_bounds_include_each_covered_pixel_across_rows() {
    let mut bounds = None;
    let spans: Vec<[u32; 3]> = semio_framework_pack_json::from_json_str(include_str!("selection-bounds.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for [start, length, coverage] in spans {
        accumulate_selection_bounds(&mut bounds, 5, start, length, coverage).unwrap();
    }
    let oracle: Vec<[u32; 3]> = serde_json::from_str(include_str!("selection-bounds.json")).unwrap();
    let pixels: Vec<_> = oracle.into_iter().filter(|row| row[2] > 0).flat_map(|row| row[0]..row[0] + row[1]).collect();
    let expected = (pixels.iter().map(|n| n % 5).min().unwrap(), pixels.iter().map(|n| n / 5).min().unwrap(), pixels.iter().map(|n| n % 5 + 1).max().unwrap(), pixels.iter().map(|n| n / 5 + 1).max().unwrap());
    assert_eq!(bounds, Some(expected));
}


#[test]
fn configured_grid_resolves_the_current_committed_dimensions() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("configured-grid.json")).unwrap();
    let document = document(false);
    let mut config = RasterConfig::default();
    config.image_grid.width = fixture["initial"]["width"].as_u64().unwrap() as u32;
    config.image_grid.height = fixture["initial"]["height"].as_u64().unwrap() as u32;
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    for commit in fixture["commits"].as_array().unwrap() {
        let payload = semio_s_artifact_raster_raster_editor::commands::set_image_grid::SetImageGrid { field: commit["field"].as_str().unwrap().into(), value: commit["value"].as_str().unwrap().into() };
        let emit = semio_s_artifact_raster_raster_editor::commands::set_image_grid::handle(&payload, &doc, &ConfigView { snapshot: &config, window: None }).unwrap();
        let [semio_s_artifact_raster_raster_editor::config::RasterConfigMutation::SetImageGrid(grid)] = emit.config_mutations.as_slice() else { panic!("one grid config mutation") };
        config.image_grid = grid.clone();
    }
    let RasterMutation::TransformImage(leaf) = transform_image_leaf(&change("resizeFromGrid", 0, 0, 0, 0, false), &document, &config).unwrap() else { panic!("transform") };
    assert_eq!(leaf.operation, fixture["expected"]["operation"].as_str().unwrap());
    assert_eq!((leaf.width, leaf.height), (fixture["expected"]["width"].as_u64().unwrap() as u32, fixture["expected"]["height"].as_u64().unwrap() as u32));
    let mutation = RasterMutation::TransformImage(leaf);
    let changed = semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation(&document, &mutation).unwrap();
    let Some(semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { image_key: Some(key), .. }) = semio_s_artifact_raster_raster_model::find_layer(&changed.layers, "ink") else { panic!("resized image") };
    let actual = changed.assets.get(key).and_then(|child| child.local_owner::<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot>()).unwrap();
    let expected = image::imageops::resize(&image::RgbaImage::new(4, 3), 320, 192, image::imageops::FilterType::Nearest);
    assert_eq!((actual.width, actual.height), expected.dimensions());
    assert_eq!(actual.frames[0].rgba8, expected.into_raw());
    let mut restored = changed.clone();
    for inverse in semio_s_artifact_raster_raster_mutations::inverse_raster_mutation(&document, &mutation).unwrap() {
        let next = semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation(&restored, &inverse).unwrap();
        retire(std::mem::replace(&mut restored, next));
    }
    assert_eq!(restored, document);
    retire(changed); retire(restored); retire(document);
}


#[test]
fn configured_filter_uses_the_committed_kind_and_amount() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("configured-grid.json")).unwrap();
    let document = document(false);
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let mut config = RasterConfig::default();
    let kind = semio_s_artifact_raster_raster_editor::commands::set_filter_kind::SetFilterKind { value: fixture["filter"]["kind"].as_str().unwrap().into() };
    let emit = semio_s_artifact_raster_raster_editor::commands::set_filter_kind::handle(&kind, &doc, &ConfigView { snapshot: &config, window: None }).unwrap();
    let [semio_s_artifact_raster_raster_editor::config::RasterConfigMutation::SetFilterOptions(options)] = emit.config_mutations.as_slice() else { panic!("filter kind mutation") };
    config.filter_kind = options.filter.clone(); config.filter_params = Some(options.params.clone());
    let amount = semio_s_artifact_raster_raster_editor::commands::set_filter_parameter::SetFilterParameter { name: "amount".into(), value: semio_framework_value::DslValue::float(fixture["filter"]["amount"].as_f64().unwrap()) };
    let emit = semio_s_artifact_raster_raster_editor::commands::set_filter_parameter::handle(&amount, &doc, &ConfigView { snapshot: &config, window: None }).unwrap();
    let [semio_s_artifact_raster_raster_editor::config::RasterConfigMutation::SetFilterOptions(options)] = emit.config_mutations.as_slice() else { panic!("filter amount mutation") };
    config.filter_kind = options.filter.clone(); config.filter_params = Some(options.params.clone());
    let payload = semio_s_artifact_raster_raster_editor::commands::apply_filter::ApplyFilter { layer_id: "ink".into(), filter: "currentFilterConfiguration".into(), params: semio_s_artifact_raster_raster_mutations_pixels::apply_filter::no_params(), press: None };
    let RasterMutation::ApplyFilter(leaf) = semio_s_artifact_raster_raster_editor::commands::apply_filter::apply_filter_leaf(&payload, &document, &config).unwrap() else { panic!("filter") };
    assert_eq!(leaf.filter, fixture["filter"]["kind"].as_str().unwrap());
    assert_eq!(leaf.params.get("amount").and_then(semio_framework_value::DslValue::as_f64), fixture["filter"]["amount"].as_f64());
    retire(document);
}

#[test]
fn a_crop_to_selection_is_the_neutral_crop_leaf_and_undoes_exactly() {
    use semio_framework_value::ToValue;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🖼️pixel-edit/🧪️tests/fixtures.json")).unwrap();
    let row = fixture["cases"].as_array().unwrap().iter().find(|row| row["payload"]["operation"] == "cropToSelection").unwrap();
    let number_of = |value: &serde_json::Value| value.as_u64().unwrap() as u32;
    let spans: Vec<_> = row["selection"].as_array().unwrap().iter().map(|span| semio_s_artifact_raster_raster_model::RasterSelectionSpan { start: number_of(&span["start"]), length: number_of(&span["length"]), coverage: number_of(&span["coverage"]) }).collect();
    let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    let spans = caller.receive_native::<_, semio_s_artifact_raster_raster_model::RasterSelectionSpans>(spans.to_value(), semio_plugin::artifact_app_laws::OriginalWorkFixture::stock());
    caller.finish();
    let selection = semio_s_artifact_raster_raster_editor::selection::RasterPixelSelection { layer_id: "ink".into(), target: "pixels".into(), width: 4, height: 3, spans };
    let config = RasterConfig { pixel_selection: Some(selection), ..RasterConfig::default() };
    let document = document(false);
    let payload = change("cropToSelection", 0, 0, 0, 0, false);
    let mutation = transform_image_leaf(&payload, &document, &config).expect("the selection bounds a crop");
    let RasterMutation::TransformImage(leaf) = &mutation else { panic!("an image transform") };
    let expected = &row["expected"];
    let number = |key: &str| expected[key].as_u64().unwrap() as u32;
    assert_eq!((leaf.operation.as_str(), leaf.x, leaf.y, leaf.width, leaf.height, leaf.bilinear), (expected["operation"].as_str().unwrap(), number("x"), number("y"), number("width"), number("height"), false), "{}", semio_framework_pack_json::to_json_string(&leaf.to_value()));
    let changed = semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation(&document, &mutation).unwrap();
    let mut restored = changed.clone();
    for inverse in semio_s_artifact_raster_raster_mutations::inverse_raster_mutation(&document, &mutation).unwrap() {
        let next = semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation(&restored, &inverse).unwrap();
        retire(std::mem::replace(&mut restored, next));
    }
    assert_eq!(restored, document);
    assert!(transform_image_leaf(&payload, &document, &RasterConfig::default()).is_err(), "a crop without a selection is refused");
    let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    caller.retire_owned(config, semio_plugin::artifact_app_laws::OriginalWorkFixture::stock());
    caller.finish();
    retire(changed);
    retire(restored);
    retire(document);
}

/// 🎚️ A typed amount beyond the filter's range stages the nearest limit instead of being dropped.
#[test]
fn a_filter_amount_beyond_its_range_stages_the_nearest_limit() {
    use semio_s_artifact_raster_raster_editor::commands::set_filter_parameter::{handle, SetFilterParameter};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("filter-amount-limits.json")).unwrap();
    let document = document(false);
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    for row in fixture["cases"].as_array().unwrap() {
        let filter = row["filter"].as_str().unwrap();
        let mut config = RasterConfig::default();
        config.filter_kind = filter.into(); config.filter_params = Some(semio_s_artifact_raster_raster_editor::config::initial_filter_params(filter));
        let amount = SetFilterParameter { name: "amount".into(), value: semio_framework_value::DslValue::float(row["typed"].as_f64().unwrap()) };
        let emit = handle(&amount, &doc, &ConfigView { snapshot: &config, window: None }).unwrap();
        let [semio_s_artifact_raster_raster_editor::config::RasterConfigMutation::SetFilterOptions(options)] = emit.config_mutations.as_slice() else { panic!("filter amount mutation: {row}") };
        assert_eq!(options.params.get("amount").and_then(semio_framework_value::DslValue::as_f64), row["staged"].as_f64(), "{row}");
    }
    retire(document);
}

/// 🫥️ Apply at the neutral amount is refused, so no history entry changes nothing; a limited amount is said in both languages.
#[test]
fn a_neutral_amount_is_refused_and_a_limited_one_is_announced() {
    use semio_s_artifact_raster_raster_editor::commands::apply_filter::changes_nothing;
    use semio_s_artifact_raster_raster_editor::commands::set_filter_parameter::{limit_notice, SetFilterParameter};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("filter-amount-limits.json")).unwrap();
    for row in fixture["neutral"].as_array().unwrap() {
        let leaf = semio_s_artifact_raster_raster_mutations_pixels::apply_filter::ApplyFilter { layer_id: "ink".into(), filter: row["filter"].as_str().unwrap().into(), params: semio_s_artifact_raster_raster_mutations_pixels::apply_filter::amount_params(row["amount"].as_f64().unwrap()), selection: None };
        assert_eq!(changes_nothing(&leaf), row["unchanged"].as_bool().unwrap(), "{row}");
    }
    let typed = |value: f64| SetFilterParameter { name: "amount".into(), value: semio_framework_value::DslValue::float(value) };
    assert_eq!(limit_notice(&typed(40.0), "brightness", "en-GB").as_deref(), Some("The amount lies between -1 and 1. It was set to 1."));
    assert_eq!(limit_notice(&typed(40.0), "brightness", "de-DE").as_deref(), Some("Die Stärke liegt zwischen -1 und 1. Sie wurde auf 1 gesetzt."));
    assert_eq!(limit_notice(&typed(0.4), "brightness", "en"), None);
}

