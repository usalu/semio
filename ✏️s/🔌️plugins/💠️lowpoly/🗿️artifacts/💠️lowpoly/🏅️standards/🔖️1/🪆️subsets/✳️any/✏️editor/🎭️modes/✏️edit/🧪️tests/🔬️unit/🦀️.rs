use super::*;

#[semio_framework_async_macros::async_test]
async fn the_default_layout_lists_the_model_window_only() {
    let json = serde_json::to_string(&layout()).expect("layout json");
    assert!(json.contains(model::LOWPOLY_PLAY_WINDOW_MAIN));
}

#[test]
fn stack_sizes_are_fractions_that_fill_the_layout() {
    for layout in [layout(), crate::editor::lowpoly::modes::paint::layout().layout] {
        let children = match layout.root {
            semio_plugin::WindowLayoutNode::Split { children, .. } => children,
            stack => vec![stack],
        };
        let sizes: Vec<f64> = children.iter().map(|child| match child { semio_plugin::WindowLayoutNode::Stack { size: Some(size), .. } => *size, _ => panic!("a sized stack") }).collect();
        assert!(sizes.iter().all(|size| *size > 0.0 && *size <= 1.0), "{sizes:?}");
        assert!((sizes.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{sizes:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn localized_engagement_and_failure_labels_follow_neutral_cases() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("locales.json")).expect("locale contract");
    assert_eq!(crate::editor::lowpoly::modes::paint::layout().label, contract["sharedPresetLabels"]["paint"].as_str().expect("shared bilingual name"));
    for case in contract["cases"].as_array().expect("cases") {
        let labels = match case["locale"].as_str().expect("explicit locale") {
            "en" => &LowpolyLabels::NATIVE_EN,
            "de" => &LowpolyLabels::NATIVE_DE,
            other => panic!("unsupported contract locale {other}"),
        };
        let snapshot = semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot::default();
        let config = LowpolyConfig::default();
        let select = semio_s_artifact_lowpoly_lowpoly_options::select::SelectState { granularity: case["granularity"].as_str().unwrap().into(), ..Default::default() };
        let engagement = lowpoly_window_engagement_with_selection(LowpolyView { snapshot: &snapshot, config: &config }, case["utility"].as_str().unwrap(), labels, &select, case["count"].as_u64().unwrap() as usize);
        let wire = serde_json::to_value(&engagement).expect("independent engagement serializer");
        let observed = serde_json::json!({
            "status": wire["status"][0]["text"],
            "placeholder": wire["input"]["placeholder"],
            "failedModel": labels.failed_model.as_str(),
            "failedUv": labels.failed_uv.as_str()
        });
        assert_eq!(observed, case["expect"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn built_in_layouts_leave_window_titles_to_localized_window_definitions() {
    let layouts = serde_json::json!([layout(), crate::editor::lowpoly::modes::paint::layout().layout]);
    fn check(value: &serde_json::Value) {
        match value {
            serde_json::Value::Object(fields) => {
                if fields.get("kind").and_then(serde_json::Value::as_str) == Some("window") {
                    assert!(fields.get("title").is_none(), "locale-specific window title must resolve from its window kind");
                }
                for child in fields.values() { check(child); }
            }
            serde_json::Value::Array(items) => { for child in items { check(child); } }
            _ => {}
        }
    }
    check(&layouts);
}

#[test]
fn escape_cancels_a_running_staged_command_after_an_open_operation() {
    use semio_s_artifact_lowpoly_lowpoly_kit::operation::{params_with, LowpolyOperation, OperationKind, OPERATION_PARAM};
    let case: serde_json::Value = serde_json::from_str(include_str!("running-job.json")).expect("running job contract");
    let snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let escape = |config: &semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig| {
        let engagement = lowpoly_window_engagement(semio_s_artifact_lowpoly_lowpoly_view::LowpolyView { snapshot: &snapshot, config }, "move", &LowpolyLabels::NATIVE_EN);
        let rows = serde_json::to_value(engagement.possible_engagements.unwrap_or_default()).expect("rows");
        rows.as_array().expect("row list").iter().filter(|row| row["shortcut"] == case["shortcut"]).map(|row| row["action"].clone()).collect::<Vec<_>>()
    };
    let idle = semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig::default();
    assert!(escape(&idle).is_empty(), "idle Escape is left to the shell, which clears the selection");
    let job = semio_s_artifact_lowpoly_lowpoly_kit::running::RunningJob::begin(case["operationId"].as_u64().expect("operation"), case["generation"].as_u64().expect("generation"));
    let running = escape(&idle);
    assert_eq!(running.len(), 1);
    assert_eq!(running[0]["action"], case["action"]);
    assert_eq!(running[0]["args"], case["args"]);
    let open = LowpolyOperation::new(OperationKind::Decimate, snapshot.objects[0].id.clone(), &[]);
    let opened = semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig { utility_params_json: params_with(&serde_json::json!({}), &[(OPERATION_PARAM, Some(&open))]), ..Default::default() };
    assert_eq!(escape(&opened).iter().map(|action| action["action"].clone()).collect::<Vec<_>>(), [serde_json::json!("canvasEscape")]);
    drop(job);
    assert!(escape(&idle).is_empty());
}

#[test]
fn paint_tools_are_app_wide_and_utilities_are_window_local() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("scopes.json")).unwrap();
    let ids = |key: &str| fixture[key].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let tools = ids("tools");
    for mode in [definition(), crate::editor::lowpoly::modes::paint::definition()] {
        assert_eq!(mode.tools.iter().map(|id| id.as_str().to_string()).collect::<Vec<_>>(), tools);
    }
    for (window, key) in [(model::definition(), "model"), (crate::editor::lowpoly::modes::paint::windows::uv::definition(), "uv")] {
        assert_eq!(window.utilities.iter().map(|id| id.as_str().to_string()).collect::<Vec<_>>(), ids(key));
    }
}
