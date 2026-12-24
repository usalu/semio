use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../../../../🔨️modules/⌨️engagement-keys/🧪️tests/🧫️fixtures/🔣️.json")).expect("engagement keys fixture")
}

fn options(value: &Value) -> Vec<WindowEngagementPossible> {
    value.as_array().expect("options").iter().map(|row| {
        let text = |name: &str| row.get(name).and_then(Value::as_str).map(str::to_string);
        WindowEngagementPossible { id: text("id").expect("id"), label: text("label").expect("label"), detail: text("detail"), shortcut: text("shortcut"), action: None }
    }).collect()
}

fn rows<'a>(fixture: &'a Value, name: &str) -> &'a [Value] {
    fixture[name].as_array().expect("rows")
}

#[test]
fn typed_numbers_take_a_point_or_a_comma() {
    let fixture = fixture();
    for row in rows(&fixture, "numbers") {
        let text = row["text"].as_str().expect("text");
        assert_eq!(engagement_number(text), row["value"].as_f64(), "{text:?}");
    }
}

#[test]
fn an_exact_key_wins_over_labels_and_prefixes() {
    let fixture = fixture();
    let options = options(&fixture["rankingOptions"]);
    for row in rows(&fixture, "ranking") {
        let first = filter_engagement_options(row["typed"].as_str().expect("typed"), &options).first().map(|option| option.id.as_str());
        assert_eq!(first, row["first"].as_str(), "{}", row["name"]);
    }
}

#[test]
fn keys_act_as_the_fixture_says() {
    let fixture = fixture();
    let defaults = options(&fixture["keyOptions"]);
    for row in rows(&fixture, "keys") {
        let own = row.get("options").map(options);
        let surface = match row["surface"].as_str().expect("surface") {
            "typing" => EngagementKeySurface::Typing,
            "control" => EngagementKeySurface::Control,
            "viewport" => EngagementKeySurface::Viewport,
            _ => EngagementKeySurface::Window,
        };
        let overrides = row.get("overrides").and_then(Value::as_object).map(|entries| entries.iter().map(|(id, keys)| (id.clone(), keys.as_str().expect("chords").to_string())).collect()).unwrap_or_default();
        let flag = |name: &str| row.get(name).and_then(Value::as_bool).unwrap_or(false);
        let event = EngagementKeyEvent { key: row["key"].as_str().expect("key"), ctrl: flag("ctrlKey"), meta: flag("metaKey"), alt: flag("altKey"), shift: flag("shiftKey") };
        let command = engagement_key_command(row.get("sessionActive").and_then(Value::as_bool).unwrap_or(true), row.get("draft").and_then(Value::as_str).unwrap_or(""), own.as_deref().unwrap_or(&defaults), surface, &overrides, event);
        let expected = match row["command"]["kind"].as_str() {
            Some("select") => Some(EngagementKeyCommand::Select(row["command"]["id"].as_str().expect("id").to_string())),
            Some("draft") => Some(EngagementKeyCommand::Draft(row["command"]["text"].as_str().expect("text").to_string())),
            Some("submit") => Some(EngagementKeyCommand::Submit(row["command"]["text"].as_str().expect("text").to_string())),
            Some("ignore") => Some(EngagementKeyCommand::Ignore),
            _ => None,
        };
        assert_eq!(command, expected, "{}", row["name"]);
    }
}

#[test]
fn a_right_click_takes_the_option_the_fixture_says() {
    let fixture = fixture();
    for row in rows(&fixture, "contextOptions") {
        let options = options(&row["options"]);
        assert_eq!(engagement_context_option(&options).map(|option| option.id.as_str()), row["expect"].as_str(), "{}", row["name"]);
    }
}
