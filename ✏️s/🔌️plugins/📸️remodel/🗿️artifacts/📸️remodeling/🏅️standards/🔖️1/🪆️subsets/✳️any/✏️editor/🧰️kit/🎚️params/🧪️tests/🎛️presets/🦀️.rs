//! 🧪️ Presets: every value is admissible, balanced is the starting point, and applying one is stable.

use super::*;

#[test]
fn every_preset_value_is_admissible_for_its_setting() {
    let presets = presets();
    assert_eq!(presets.iter().map(|preset| preset.id.as_str()).collect::<Vec<_>>(), ["fast", "balanced", "detailed"]);
    for preset in &presets {
        for (record, patch) in preset.settings.as_object().expect("settings object") {
            let group = PARAM_GROUPS.iter().find(|group| group.record == record).expect("known record");
            for (id, value) in patch.as_object().expect("record patch") {
                let field = group.fields.iter().find(|field| field.id == id).expect("known setting");
                match field.control {
                    ParamControl::Number { min, max, .. } => assert!(value.as_f64().is_some_and(|number| (min..=max).contains(&number)), "{} {record}.{id}", preset.id),
                    ParamControl::Choice(choices) => {
                        let text = value.as_str().map(str::to_string).unwrap_or_else(|| value.as_f64().map(|number| number.to_string()).unwrap_or_default());
                        assert!(choices.iter().any(|choice| choice.id == text), "{} {record}.{id}", preset.id);
                    }
                    ParamControl::Toggle => assert!(value.as_bool().is_some(), "{} {record}.{id}", preset.id),
                }
            }
        }
    }
}

#[test]
fn balanced_is_the_default_and_every_preset_is_recognised_after_applying_it() {
    let defaults = ReconstructionParams::default();
    assert_eq!(matching_preset(&defaults).map(|preset| preset.id), Some("balanced".to_string()));
    for preset in presets() {
        let applied = apply_preset(&defaults, &preset).expect("preset applies");
        assert_eq!(matching_preset(&applied).map(|found| found.id), Some(preset.id.clone()));
        assert_eq!(applied.motion, defaults.motion);
        assert_eq!(applied.geo, defaults.geo);
    }
}

#[test]
fn every_setting_explains_itself_in_both_languages() {
    for field in PARAM_GROUPS.iter().flat_map(|group| group.fields) {
        assert!(!field.help_en.is_empty() && !field.help_de.is_empty() && field.help_en != field.help_de, "{}", field.id);
    }
}
