use super::*;

include!("📨️app-command-laws/🦀️.rs");

include!("🎞️app-frame-laws/🦀️.rs");

include!("🚫️codec-refusal-laws/🦀️.rs");

include!("📚️fixture-corpus-laws/🦀️.rs");

include!("🗃️archive-load-host-laws/🦀️.rs");

include!("📸️projection-laws/🦀️.rs");

#[test]
fn matches_the_shared_window_scope_corpus() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../🧫️fixtures/🎚️media-port-scope/🔣️.json"
    ))
    .unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let input = row["input"].as_str().unwrap();
        let parsed = parse_media_export_port(input);
        assert_eq!(parsed.is_ok(), row["valid"].as_bool().unwrap(), "{input}");
        if let Ok((port, scope)) = parsed {
            assert_eq!(Some(port), row["base"].as_str());
            assert_eq!(scope.map(|stamp| stamp.0), row["window"].as_str());
            assert_eq!(scope.map(|stamp| stamp.1.to_string()).as_deref(), row["generation"].as_str());
            if let Some((window, generation)) = scope {
                assert_eq!(qualify_media_export_port(port, window, generation).unwrap(), input);
            }
        }
    }
}
