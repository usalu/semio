//! 📊️ Counter presentation follows the shared portable vector.
use super::*;

#[test]
fn localized_counters_and_resolved_ratio_follow_the_vector() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️counter-display.json")).unwrap();
    for row in fixture["rows"].as_array().unwrap() {
        let definitions: Vec<_> = row["definitions"].as_array().unwrap().iter().map(|value| semio_framework_tool_run::ToolRunCounterDefinition { id: value["id"].as_str().unwrap().into(), label: semio_ui_locale::LocalizedLabel::native(value["en"].as_str().unwrap(), value["de"].as_str().unwrap()) }).collect();
        let values: Vec<_> = row["values"].as_array().unwrap().iter().map(|value| semio_framework_tool_run::ToolRunCounter { counter: value["counter"].as_u64().unwrap() as u16, value: value["value"].as_u64().unwrap() }).collect();
        for (locale, expected, resolved) in [(Locale::En, "expectedEn", "resolvedEn"), (Locale::De, "expectedDe", "resolvedDe")] {
            let rows = panel_counter_rows(&definitions, &values, locale);
            let actual: Vec<_> = rows.iter().map(|(_, _, label, value)| format!("{label}: {value}")).collect();
            let want: Vec<_> = row[expected].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect();
            assert_eq!(actual, want);
            assert_eq!(panel_resolved_text(&rows).as_deref(), row[resolved].as_str());
        }
    }
}
