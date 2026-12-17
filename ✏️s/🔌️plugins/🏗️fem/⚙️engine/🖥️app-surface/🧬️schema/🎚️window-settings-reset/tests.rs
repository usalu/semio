use super::*;
use semio_plugin::ViewWindowInstance;
use semio_ui_locale::{Locale, Terminology};

#[test]
fn reset_target_uses_the_exact_addressed_window() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("targets.json")).unwrap();
    for case in cases {
        let mut view = ViewModel::new(Locale::En, Terminology::Native);
        view.window_id = case["addressed"].as_str().map(str::to_owned);
        view.window_instances = [("model-left", "model"), ("results-right", "results"), ("other", "outline")]
            .into_iter().map(|(id, kind)| ViewWindowInstance { id: id.into(), window_kind_id: kind.into() }).collect();
        let command = ResetWindowSettings { window_id: case["payload"]["windowId"].as_str().map(str::to_owned) };
        let result = command.target(Some(&view), "model", "results");
        if let Some(code) = case["fault"].as_str() {
            assert_eq!(result.unwrap_err().code(), code);
        } else {
            assert_eq!(result.unwrap(), (case["target"].as_str().unwrap(), case["kind"].as_str().unwrap()));
        }
    }
}
