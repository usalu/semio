//! 📎️ Every limit of DIN 4108 that waits for confirmation stands in the registry: no check writes its number, and every row is cited by a check.

use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_artifact_norm_din4108_checks::part_3::{AnnexADryingExposure, catalogue::PeriodBasis, material_limits::CondensateMaterials};
use semio_s_artifact_norm_din4108_checks::{bb_2, part_2, part_3, part_4};
use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, entry};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, ClimateZoneDe, NDP_TABLE, ndp_common};
use std::collections::BTreeSet;

const PREFIX: &str = "ndp.din4108-";
const SOURCES: &[(&str, &str)] = &[
    ("🌉️bb-2-thermal-bridges/category-reference.rs", include_str!("../../🌉️bb-2-thermal-bridges/category-reference.rs")),
    ("🌉️bb-2-thermal-bridges/detail-corrigendum.rs", include_str!("../../🌉️bb-2-thermal-bridges/detail-corrigendum.rs")),
    ("🌉️bb-2-thermal-bridges/🦀️.rs", include_str!("../../🌉️bb-2-thermal-bridges/🦀️.rs")),
    ("🌡️part-6-u-value-checks/🦀️.rs", include_str!("../../🌡️part-6-u-value-checks/🦀️.rs")),
    ("🍂️part-8/steady-humidity.rs", include_str!("../../🍂️part-8/steady-humidity.rs")),
    ("🍂️part-8/🦀️.rs", include_str!("../../🍂️part-8/🦀️.rs")),
    ("💧️part-3-moisture/🌧️rain/🦀️.rs", include_str!("../../💧️part-3-moisture/🌧️rain/🦀️.rs")),
    ("💧️part-3-moisture/🏠️roof-cases/🦀️.rs", include_str!("../../💧️part-3-moisture/🏠️roof-cases/🦀️.rs")),
    ("💧️part-3-moisture/📇️catalogue/masonry-cladding.rs", include_str!("../../💧️part-3-moisture/📇️catalogue/masonry-cladding.rs")),
    ("💧️part-3-moisture/📇️catalogue/🦀️.rs", include_str!("../../💧️part-3-moisture/📇️catalogue/🦀️.rs")),
    ("💧️part-3-moisture/📊️annex-a-period/🦀️.rs", include_str!("../../💧️part-3-moisture/📊️annex-a-period/🦀️.rs")),
    ("💧️part-3-moisture/📏️material-limits/🦀️.rs", include_str!("../../💧️part-3-moisture/📏️material-limits/🦀️.rs")),
    ("💧️part-3-moisture/📐️cases/🌬️ventilated-roof/🦀️.rs", include_str!("../../💧️part-3-moisture/📐️cases/🌬️ventilated-roof/🦀️.rs")),
    ("💧️part-3-moisture/📐️cases/🦀️.rs", include_str!("../../💧️part-3-moisture/📐️cases/🦀️.rs")),
    ("💧️part-3-moisture/🦀️.rs", include_str!("../../💧️part-3-moisture/🦀️.rs")),
    ("📊️part-4-design-values/🦀️.rs", include_str!("../../📊️part-4-design-values/🦀️.rs")),
    ("📚️design-cases/🦀️.rs", include_str!("../../📚️design-cases/🦀️.rs")),
    ("🔧️part-10-application-types/🦀️.rs", include_str!("../../🔧️part-10-application-types/🦀️.rs")),
    ("🚫️input-gaps/🦀️.rs", include_str!("../../🚫️input-gaps/🦀️.rs")),
    ("🦀️.rs", include_str!("../../🦀️.rs")),
    ("🧮️resistance-helpers/🦀️.rs", include_str!("../../🧮️resistance-helpers/🦀️.rs")),
    ("🧱️part-2-minimum-insulation/📋️scope/🌉️junction/🦀️.rs", include_str!("../../🧱️part-2-minimum-insulation/📋️scope/🌉️junction/🦀️.rs")),
    ("🧱️part-2-minimum-insulation/📋️scope/🦀️.rs", include_str!("../../🧱️part-2-minimum-insulation/📋️scope/🦀️.rs")),
    ("🧱️part-2-minimum-insulation/🦀️.rs", include_str!("../../🧱️part-2-minimum-insulation/🦀️.rs")),
    ("🧷️part-11-bonding/ageing.rs", include_str!("../../🧷️part-11-bonding/ageing.rs")),
    ("🧷️part-11-bonding/🦀️.rs", include_str!("../../🧷️part-11-bonding/🦀️.rs")),];

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn after_string(rest: &str) -> &str {
    let mut escaped = false;
    let end = rest.char_indices().find(|(_, letter)| {
        let closes = *letter == '"' && !escaped;
        escaped = *letter == '\\' && !escaped;
        closes
    });
    end.map_or("", |(index, _)| &rest[index + 1..])
}

/// 🔢️ The decimal numbers in the code of a source file, without its comments, texts, character literals and test module, and without the examples and ranges of its input fields.
fn decimals(source: &str) -> Vec<f64> {
    let mut rest = source.split("#[cfg(test)]\nmod ").next().unwrap_or(source);
    let mut found = Vec::new();
    let mut named = false;
    while let Some(letter) = rest.chars().next() {
        let tail = &rest[letter.len_utf8()..];
        if rest.starts_with("//") {
            rest = rest.find('\n').map_or("", |end| &rest[end..]);
        } else if letter == '"' {
            rest = after_string(tail);
        } else if letter == '\'' && tail.starts_with('\\') {
            rest = tail.get(2..).and_then(|text| text.find('\'').map(|end| &text[end + 1..])).unwrap_or("");
        } else if letter == '\'' && tail.chars().nth(1) == Some('\'') {
            rest = &tail[tail.chars().next().map_or(0, char::len_utf8) + 1..];
        } else if rest.starts_with(".example(") || rest.starts_with(".range(") {
            rest = rest.find(')').map_or("", |end| &rest[end..]);
        } else if letter.is_ascii_digit() && !named {
            let length = rest.char_indices().find(|(index, next)| {
                let exponent = matches!(*next, '+' | '-') && rest[..*index].ends_with(['e', 'E']);
                let fraction = *next == '.' && !rest[..*index].contains('.') && rest[index + 1..].starts_with(|digit: char| digit.is_ascii_digit());
                !(next.is_ascii_alphanumeric() || *next == '_' || exponent || fraction)
            }).map_or(rest.len(), |(index, _)| index);
            let number = &rest[..length];
            if number.contains('.') {
                found.push(number.replace('_', "").trim_end_matches("f64").parse().unwrap_or_else(|error| panic!("{number}: {error}")));
            }
            rest = &rest[length..];
            continue;
        } else {
            named = letter.is_alphanumeric() || letter == '_';
            rest = tail;
            continue;
        }
        named = false;
    }
    found
}

#[test]
fn no_check_writes_a_number_that_the_registry_holds() {
    let fixture = fixture();
    let neutral: Vec<f64> = fixture["neutral"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
    let mut rows: Vec<f64> = NDP_TABLE.iter().filter(|row| row.id.starts_with(PREFIX)).map(|row| ndp_common(row.id).abs()).filter(|value| !neutral.contains(value)).collect();
    rows.sort_by(f64::total_cmp);
    rows.dedup();
    let mut written = Vec::new();
    for (file, source) in SOURCES {
        let numbers = decimals(source);
        for value in &rows {
            let count = numbers.iter().filter(|number| *number == value).count();
            if count > 0 {
                written.push(format!("{file} {value} {count}"));
            }
        }
    }
    let allowed: Vec<String> = fixture["written"].as_array().unwrap().iter().map(|row| format!("{} {} {}", row["file"].as_str().unwrap(), row["value"].as_f64().unwrap(), row["count"])).collect();
    assert_eq!(written, allowed);
}

fn case_checks() -> Vec<CheckResult> {
    let fixture = fixture();
    fixture["cases"].as_array().unwrap().iter().enumerate().flat_map(|(index, row)| {
        let entry = entry::<Din4108Cases>(row["entry"].as_str().unwrap()).unwrap_or_else(|| panic!("{row}"));
        let mut case = Din4108Cases::new_document_case(&entry, &format!("case-{index}"));
        for (key, value) in row["values"].as_object().unwrap() {
            assert!(entry.inputs.contains(&key.as_str()), "{} has no input {key}", entry.id);
            if let Some(number) = value.as_f64() {
                case.values.numbers.insert(key.clone(), number);
            } else {
                case.values.texts.insert(key.clone(), value.as_str().unwrap().into());
            }
        }
        Din4108Cases::evaluate(&entry, AnnexChoice::De, &case)
    }).collect()
}

fn document_checks() -> Vec<CheckResult> {
    let dwelling = Din4108Snapshot::compliant_etics_dwelling();
    let wall = dwelling.elements.iter().find(|element| element.id == "wall-north").unwrap();
    let mut checks = vec![part_2::check_surface_mass(wall), part_2::check_f_rsi(wall, 20.0, 0.5)];

    for (kind, adjacent) in [("wall", "exterior"), ("wall", "unheated"), ("roof", "exterior"), ("floor", "exterior"), ("floor", "ground"), ("frameOpaque", "exterior"), ("rollerShutterBox", "exterior"), ("unlisted", "exterior")] {
        for (density, usage, indoor) in [(2000.0, "residential", 20.0), (10.0, "residential", 20.0), (2000.0, "nonResidential", 15.0)] {
            let mut element = wall.clone();
            element.kind = kind.into();
            element.adjacent = adjacent.into();
            for layer in &mut element.layers {
                layer.density = density;
            }
            checks.push(part_2::check_minimum_r(&element, usage, indoor));
        }
    }

    let framed = dwelling.clone().with_timber_frame_wall();
    checks.push(part_2::check_minimum_r(framed.elements.iter().find(|element| element.id == "wall-timber-east").unwrap(), "residential", 20.0));

    let mut zone = dwelling.zones[0].clone();
    let window = zone.windows[0].clone();
    zone.windows = ["S", "E", "NE", "N"].into_iter().map(|orientation| {
        let mut window = window.clone();
        window.id = format!("window-{orientation}");
        window.orientation = orientation.into();
        window.g_value = 0.3;
        window
    }).collect();
    for heaviness in ["heavy", "medium", "light"] {
        for night in ["none", "moderate", "high"] {
            zone.heaviness = heaviness.into();
            zone.night_ventilation = night.into();
            for climate in [ClimateZoneDe::Zone1, ClimateZoneDe::Zone2, ClimateZoneDe::Zone3] {
                checks.push(part_2::check_summer_heat(&zone, climate, &[], "residential"));
            }
        }
    }
    zone.windows[0].inclination_deg = 45.0;
    checks.push(part_2::check_summer_heat(&zone, ClimateZoneDe::Zone1, &[], "residential"));
    let mut opening = wall.clone();
    opening.kind = "window".into();
    opening.zone_id = zone.id.clone();
    checks.push(part_2::check_summer_heat(&zone, ClimateZoneDe::Zone1, &[opening], "residential"));

    for material in part_4::DESIGN_LAMBDA_MATERIALS {
        let mut element = wall.clone();
        element.layers[0].material_id = (*material).into();
        checks.push(part_4::check_design_lambda(&element, 0));
    }

    for category in [bb_2::BB2_DETAILED, bb_2::BB2_CATEGORY_A, bb_2::BB2_CATEGORY_B] {
        let mut bridges = dwelling.thermal_bridges.clone();
        for bridge in &mut bridges {
            bridge.bb2_type = category.into();
        }
        checks.push(bb_2::check_equivalence(&bridges, &dwelling.elements, true));
    }

    let mut insulated_inside = wall.clone();
    insulated_inside.layers = vec![wall.layers[2].clone(), wall.layers[1].clone()];
    for (layer, (thickness, lambda, mu)) in insulated_inside.layers.iter_mut().zip([(0.04, 0.035, 100.0), (0.2, 2.1, 100.0)]) {
        layer.thickness_m = thickness;
        layer.lambda = lambda;
        layer.mu = mu;
    }
    for (kind, roof_exposure) in [("wall", None), ("roof", Some(AnnexADryingExposure::UnshadedDarkRoof))] {
        insulated_inside.kind = kind.into();
        let materials = CondensateMaterials { limited_capillarity: false, materials_resist_damage: true, timber_increase_pp: 0.0, wood_product_increase_pp: 0.0 };
        checks.extend(part_3::check_period_balance(&insulated_inside, "residential", PeriodBasis { site_scope: Some(true), roof_exposure, materials: Some(materials) }));
    }
    checks
}

#[test]
fn every_registry_row_is_cited_by_a_check() {
    let checks: Vec<CheckResult> = document_checks().into_iter().chain(case_checks()).collect();
    let cited: BTreeSet<&str> = checks.iter().flat_map(|check| check.ndps().iter().map(String::as_str)).collect();
    let silent: Vec<&str> = NDP_TABLE.iter().map(|row| row.id).filter(|id| id.starts_with(PREFIX) && !cited.contains(id)).collect();
    assert_eq!(silent, Vec::<&str>::new(), "rows no check cites");
}
