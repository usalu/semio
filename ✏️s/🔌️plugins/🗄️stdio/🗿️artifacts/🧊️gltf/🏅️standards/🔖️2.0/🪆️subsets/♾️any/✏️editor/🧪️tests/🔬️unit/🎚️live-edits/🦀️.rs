//! 🎚️ Every command a continuous control streams, through the mounted app: a press previews, commits one undo step or leaves no trace, and a
//! refused input never stops the next command.

use super::*;
use semio_framework_value::DslValue;
use semio_plugin::PluginApp;

type App = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<GltfAnyEditor>>;

fn value(json: &serde_json::Value) -> DslValue {
    match json {
        serde_json::Value::String(text) => DslValue::String(text.clone()),
        serde_json::Value::Number(number) => DslValue::float(number.as_f64().expect("number")),
        serde_json::Value::Bool(flag) => DslValue::Bool(*flag),
        other => panic!("unsupported argument {other}"),
    }
}

fn arguments(case: &serde_json::Value, extra: &[(&str, serde_json::Value)]) -> DslValue {
    let bound = case["args"].as_object().expect("args").iter().map(|(key, entry)| (key.clone(), value(entry)));
    DslValue::Object(bound.chain(extra.iter().map(|(key, entry)| (key.to_string(), value(entry)))).collect())
}

async fn run(app: &mut App, action: &str, args: Option<DslValue>, meta: &semio_plugin::ActionMeta, cx: &mut semio_plugin::StepContext<'_>) -> Result<(), String> {
    let reserved = matches!(action, "undo" | "redo");
    let admitted = dispatch(app, action, args, meta, cx).await.map_err(|failure| format!("{failure:?}"))?;
    if reserved {
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(app, admitted, cx).await.map_err(|failure| format!("{failure:?}"))?;
    }
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::settle_registered_typed_operation(app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, cx).await).map_err(|failure| format!("{failure:?}"))?;
    semio_plugin::artifact_app_laws::drain_maintenance_pressure(app, cx);
    Ok(())
}

fn shown(app: &App, pointer: &str) -> Option<f64> {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::serialize_gltf_document;
    let document: serde_json::Value = serde_json::from_slice(&serialize_gltf_document(&app.snapshot().expect("projection"))).expect("glTF JSON");
    document.pointer(pointer).and_then(serde_json::Value::as_f64)
}

fn close_to(found: Option<f64>, expected: Option<f64>) -> bool {
    match (found, expected) {
        (Some(found), Some(expected)) => (found - expected).abs() < 1e-6,
        (found, expected) => found == expected,
    }
}

async fn law(case_name: &str) {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️live-edits.json")).expect("fixture");
    let start = <GltfAnyEditor as ArtifactEditor>::decode_natural_file(fixture["document"].to_string().as_bytes()).expect("the document opens");
    let presses = fixture["presses"].as_array().expect("presses").iter().map(|case| (case, true));
    let views = fixture["views"].as_array().expect("views").iter().map(|case| (case, false));
    let (case, edits) = presses.chain(views).find(|(case, _)| case["name"].as_str() == Some(case_name)).expect("a case of the fixture");
    let (name, action) = (case["name"].as_str().expect("name"), case["action"].as_str().expect("action"));
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::new_registered_app::<semio_plugin::EditorApp<GltfAnyEditor>, _>(async { semio_plugin::App { definition: create_gltf_any_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let effects = vec![semio_s_artifact_stdio_contract::load_example_effect(&start, GLTF_ANY_DOCUMENT_SCHEMA)];
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::load_published_documents(&mut app, &effects, &mut identity, scope.cx()).await).expect("the host loads the start document");
    let press = |gesture: &str, field: &str, commit: bool| Some(arguments(case, &[("value", case[field].clone()), ("gesture", serde_json::json!(gesture)), ("commit", serde_json::json!(commit))]));
    let pointer = case["pointer"].as_str().unwrap_or_default();
    let before = shown(&app, pointer);
    for gesture_step in [press("g1", "tick", false), press("g1", "tick", false), press("g1", "commit", true)].into_iter().enumerate() {
        let (at, args) = gesture_step;
        run(&mut app, action, args, &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{name} press {at}: {failure}"));
        if edits && at < 2 {
            assert!(close_to(shown(&app, pointer), before), "{name}: a tick publishes nothing");
        }
    }
    if edits {
        let expected = case["expected"].as_f64();
        assert!(close_to(shown(&app, pointer), expected), "{name}: {:?} {expected:?}", shown(&app, pointer));
        run(&mut app, "undo", None, &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{name} undo: {failure}"));
        assert!(close_to(shown(&app, pointer), before), "{name}: the press is one undo step");
    }
    let settled = shown(&app, pointer);
    run(&mut app, action, press("g2", "tick", false), &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{name} second press: {failure}"));
    run(&mut app, action, Some(arguments(case, &[("gesture", serde_json::json!("g2")), ("abort", serde_json::json!("blur"))])), &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{name} abort: {failure}"));
    assert!(close_to(shown(&app, pointer), settled), "{name}: an aborted press leaves no trace");
    assert!(run(&mut app, action, Some(arguments(case, &[("value", case["refused"].clone())])), &meta, scope.cx()).await.is_err(), "{name}: the input is refused");
    run(&mut app, action, press("g3", "tick", false), &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{name} press after a refusal: {failure}"));
    assert!(run(&mut app, action, press("g3", "refused", false), &meta, scope.cx()).await.is_err(), "{name}: a refused tick");
    run(&mut app, action, press("g3", "commit", true), &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{name} commit after a refusal: {failure}"));
    if edits {
        assert!(close_to(shown(&app, pointer), case["expected"].as_f64()), "{name}: the commit after a refusal applies");
    }
    run(&mut app, "gltfRenameEntity", Some(DslValue::object([("id".to_string(), DslValue::String("node-0".into())), ("value".to_string(), DslValue::String("Renamed".into()))])), &meta, scope.cx()).await.unwrap_or_else(|failure| panic!("{name}: the next command: {failure}"));
    assert_eq!(app.snapshot().expect("projection").document.nodes[0].name.as_deref(), Some("Renamed"), "{name}");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::editing::fixture_mounted_owner_policy(), scope.cx()).expect("original caller paid app close");
}

macro_rules! laws {
    ($($test:ident: $case:literal),+ $(,)?) => {
        $(
            #[semio_framework_async_macros::async_test]
            async fn $test() {
                law($case).await;
            }
        )+
    };
}

laws! {
    a_base_colour_press: "base colour",
    a_metallic_slider_press: "metallic slider",
    a_new_extension_slider_press: "new extension slider",
    a_light_colour_press: "light colour",
    a_morph_weight_slider_press: "morph weight slider",
    a_position_press: "position",
    an_exposure_slider_press: "exposure slider",
}
