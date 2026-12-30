//! 🧪️ `field_meta_coverage` — moved out of `🏷️field-meta/🦀️.rs` into its canonical test implementation.
use crate::field_meta::*;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

#[test]
fn every_default_leaf_has_en_de_label() {
    let doc = Din18599Snapshot::default();
    let json = semio_s_artifact_norm_din18599_io::text::snapshot::encode_din18599_snapshot_json(&doc);
    let value: serde_json::Value = serde_json::from_str(&json).expect("json");
    let mut missing = Vec::new();
    walk("", &value, &mut missing);
    assert!(missing.is_empty(), "missing field-meta for: {missing:?}");
    for row in include_str!("🔣️evidence-labels.tsv").lines().skip(1) {
        let [path, en, de] = row.split('\t').collect::<Vec<_>>()[..] else { panic!("three columns: {row}") };
        let label = din18599_field_meta(path).expect(path).label;
        assert_eq!((label.en, label.de), (en, de), "{path}");
    }
}

fn walk(path: &str, value: &serde_json::Value, missing: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let child = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                if matches!(v, serde_json::Value::Object(_) | serde_json::Value::Array(_)) {
                    walk(&child, v, missing);
                } else if din18599_field_meta(&child).is_none() && din18599_field_meta(&to_template(&child)).is_none() {
                    missing.push(child);
                } else if let Some(meta) = din18599_field_meta(&child).or_else(|| din18599_field_meta(&to_template(&child))) {
                    assert!(!meta.label.en.is_empty() && !meta.label.de.is_empty(), "{child}");
                }
            }
        }
        serde_json::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                let child = format!("{path}[{i}]");
                walk(&child, v, missing);
            }
        }
        _ => {}
    }
}

fn to_template(path: &str) -> String {
    let mut out = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' {
            out.push_str("[]");
            while let Some(x) = chars.next() {
                if x == ']' {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn fan_schedule_has_localized_editable_choices() {
    let path = "zones[id=office].fanSchedule";
    let field = super::din18599_field_meta(path).expect("fan schedule field");
    let choices = field.choices().expect("named schedules");
    assert_eq!(choices.iter().map(|choice| choice.value).collect::<Vec<_>>(), ["generic", "individualOffice2018", "groupOffice2018", "classroomOrKindergarten2018"]);
    assert!(choices.iter().all(|choice| !choice.label_en.is_empty() && !choice.label_de.is_empty()));
    assert!(semio_s_artifact_norm_din18599_mutations::EDIT_RULES.can_set_field(path));
}

/// 🌦️ Every month of both climate lists is an editable field with its name, its unit, the limits of the schema and the reference value beside it.
#[test]
fn every_month_of_the_climate_is_a_named_bounded_field() {
    use semio_s_plugin_norm_app_surface::UnitId;
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/📸️snapshot/🔣️.json")).expect("schema");
    let reference = semio_s_artifact_norm_din18599_model::MonthlyClimate::potsdam_reference();
    let months = [("January", "Januar"), ("February", "Februar"), ("March", "März"), ("April", "April"), ("May", "Mai"), ("June", "Juni"), ("July", "Juli"), ("August", "August"), ("September", "September"), ("October", "Oktober"), ("November", "November"), ("December", "Dezember")];
    for (list, symbol, unit, values) in [("thetaEC", "θ_e", UnitId::Celsius, reference.theta_e_c), ("gHWM2", "G_h", UnitId::WattPerSquareMetre, reference.g_h_w_m2)] {
        let bounds = &schema["$defs"]["MonthlyClimate"]["properties"][list]["items"];
        for (index, ((en, de), value)) in months.into_iter().zip(values).enumerate() {
            let field = din18599_field_meta(&format!("climate.{list}[{index}]")).expect("month");
            assert_eq!((field.label.en, field.label.de), (format!("{en} {symbol}").as_str(), format!("{de} {symbol}").as_str()));
            let range = field.range.expect("limits");
            assert_eq!((Some(range.min), Some(range.max)), (bounds["minimum"].as_f64(), bounds["maximum"].as_f64()), "{list}");
            let help = field.help.expect("reference value");
            assert_eq!((help.en, help.de), (format!("Potsdam reference climate: {value} {}", unit.symbol()).as_str(), format!("Potsdamer Referenzklima: {} {}", value.to_string().replace('.', ","), unit.symbol()).as_str()));
            assert!(!field.read_only && field.unit() == Some(unit.symbol()));
        }
    }
}
