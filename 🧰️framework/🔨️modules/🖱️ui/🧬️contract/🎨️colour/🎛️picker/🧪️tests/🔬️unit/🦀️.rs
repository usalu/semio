//! 🧪️ Picker sessions against the shared cases.
use super::*;

fn number(value: &serde_json::Value, index: usize) -> f64 {
    value[index].as_f64().unwrap()
}

fn model(value: &serde_json::Value) -> ColourModel {
    ColourModel::ALL.into_iter().find(|model| Some(model.id()) == value.as_str()).unwrap()
}

#[test]
fn picker_sessions_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["sessions"].as_array().unwrap() {
        let mut session = PickerSession::new(row["open"].as_str().unwrap(), model(&row["model"]));
        for step in row["steps"].as_array().unwrap() {
            let context = format!("{} {step}", row["name"]);
            let mut refused = None;
            let mut taken = None;
            if let Some(values) = step.get("hsb") {
                session.set_hsb(number(values, 0), number(values, 1), number(values, 2));
            } else if let Some(values) = step.get("field") {
                assert!(session.set_field(number(values, 0) as usize, number(values, 1)), "{context}");
            } else if let Some(id) = step.get("model") {
                session.set_model(model(id));
            } else if let Some(values) = step.get("area") {
                session.set_area(number(values, 0), number(values, 1));
            } else if let Some(position) = step.get("huePosition") {
                session.set_hue_position(position.as_f64().unwrap());
            } else if let Some(value) = step.get("follow") {
                session.follow(value.as_str().unwrap());
            } else if let Some(text) = step.get("text") {
                refused = session.set_text(text.as_str().unwrap()).err().map(|refusal| match refusal {
                    ColourRefusal::Empty => "empty",
                    ColourRefusal::TooLong => "tooLong",
                    ColourRefusal::Syntax => "syntax",
                    ColourRefusal::Function => "function",
                });
            } else if let Some(key) = step.get("areaKey") {
                taken = Some(session.area_key(key[0].as_str().unwrap(), key[1].as_bool().unwrap()));
            } else {
                let key = &step["hueKey"];
                taken = Some(session.hue_key(key[0].as_str().unwrap(), key[1].as_bool().unwrap()));
            }
            if let Some(hex) = step.get("hex") {
                assert_eq!(session.hex(), hex.as_str().unwrap(), "{context}");
            }
            if let Some(hue) = step.get("hue") {
                assert_eq!(session.hsb()[0].round(), hue.as_f64().unwrap(), "{context}");
            }
            if let Some(inside) = step.get("inGamut") {
                assert_eq!(session.in_gamut(), inside.as_bool().unwrap(), "{context}");
            }
            if let Some(reason) = step.get("refused") {
                assert_eq!(refused, reason.as_str(), "{context}");
            }
            if let Some(alpha) = step.get("alpha") {
                assert_eq!(session.alpha_dropped().map(|alpha| (alpha * 100.0).round()), alpha.as_f64(), "{context}");
            }
            if let Some(expected) = step.get("taken") {
                assert_eq!(taken, expected.as_bool(), "{context}");
            }
        }
    }
}
