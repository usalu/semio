//! 🔧️ DIN 4108-10 of the compliance checks: the application type codes and the product property rows. See [`super`].

//#region 🔖️ComplianceHelpers
// #region 🔖️Part10
use crate::*;
use semio_s_plugin_norm_compliance::design_case::InputChoice;

/// 📋️ DIN 4108-10 Table 1 application-type codes.
pub const APPLICATION_TYPES: &[&str] = &[
    "DAD", "DAA", "DUK", "DZ", "DI", "DEO", "DES", "WAB", "WAA", "WAP", "WZ", "WH", "WI", "WTH", "WTR", "PW", "PB",
];

/// 🏷️ Required DIN 4108-10 application types from element kind / layer position / adjacent: PW is for walls and PB for floor slabs against soil, WTR for walls between rooms.
/// See https://de.wikipedia.org/wiki/Dämmstoff
pub fn required_application_types(element: &EnvelopeElement, layer_index: usize) -> &'static [&'static str] {
    let n = element.layers.len().max(1);
    let exteriorish = layer_index >= n / 2;
    match element.kind.as_str() {
        "roof" => {
            if exteriorish { &["DAD", "DAA", "DUK", "DZ"] } else { &["DI", "DZ"] }
        }
        "floor" => {
            if element.adjacent == "ground" { &["DEO", "DES", "PB"] } else { &["DEO", "DES", "DI"] }
        }
        "wall" | "frameOpaque" | "rollerShutterBox" => {
            if ["cellar", "unheated", "otherHeated"].contains(&element.adjacent.as_str()) {
                &["WI", "WZ", "WTH", "WTR"]
            } else if exteriorish && element.adjacent == "ground" {
                &["PW", "WAP", "WAB", "WAA", "WH"]
            } else if exteriorish {
                &["WAP", "WAB", "WAA", "WH"]
            } else {
                &["WI", "WZ", "WTH", "WTR"]
            }
        }
        _ => APPLICATION_TYPES,
    }
}

fn min_compressive_for(app: &str) -> &'static str {
    match app {
        "DEO" | "DES" | "PW" | "PB" => "dk",
        "WAP" | "WAB" | "DAD" | "DAA" => "dm",
        _ => "dh",
    }
}

/// 💧 DIN 4108-10 Table 1 minimum water-absorption class for an application type.
pub fn min_water_for(app: &str) -> &'static str {
    match app {
        "WAP" | "WAB" | "WAA" | "PW" | "PB" | "DUK" => "wf",
        "DEO" | "DES" => "wd",
        _ => "wk",
    }
}

/// 🪢 DIN 4108-10 Table 1 minimum tensile class for an application type.
pub fn min_tensile_for(app: &str) -> &'static str {
    match app {
        "WAP" | "WAB" | "DEO" | "DES" | "PW" | "PB" => "tf",
        _ => "tk",
    }
}

/// 🔊 DIN 4108-10 Table 1 minimum acoustic class for an application type.
pub fn min_acoustic_for(app: &str) -> &'static str {
    match app {
        "DES" | "DEO" => "sm",
        _ => "sh",
    }
}

/// ✅️ DIN 4108-10 application type of a layer: a type that does not belong to the position fails; the property classes stay open, because their minimums are not read in print. `dk` means no compressive load capacity.
/// See https://www.energie-experten.org/bauen-und-sanieren/daemmung/daemmstoffe/einteilung
pub fn check_application(element: &EnvelopeElement, layer_index: usize) -> CheckResult {
    let layer = &element.layers[layer_index];
    let subject = SubjectRef::new(
        &element.id,
        layer_field_path(&element.id, &layer.id, "applicationType"),
        loc(&format!("Layer {}", layer.id), &format!("Schicht {}", layer.id)),
    );
    let insulation = layer.lambda < 0.1 && layer.thickness_m > 0.0;
    let tagged = !(layer.application_type.is_empty()
        && layer.compressive_class.is_empty()
        && layer.water_class.is_empty()
        && layer.tensile_class.is_empty()
        && layer.acoustic_class.is_empty());
    if !insulation && !tagged {
        return CheckResult::assess(
            format!("din4108-10.app.{}.{}", element.id, layer.id),
            "DIN 4108-10",
            ClauseId::new("DIN 4108-10", "Table 1", "application"),
            subject,
            loc("Insulation application type", "Anwendungsgebiet Dämmstoff"),
        )
        .not_applicable(loc(
            "Layer is not an insulation product under DIN 4108-10.",
            "Schicht ist kein Dämmstoff nach DIN 4108-10.",
        ))
        .annex(AnnexChoice::De)
        .build();
    }
    let required = required_application_types(element, layer_index);
    let ok_type = insulation && required.iter().any(|c| *c == layer.application_type.as_str());
    let unread = [&layer.compressive_class, &layer.tensile_class, &layer.acoustic_class].into_iter().map(String::as_str).filter(|class| ["dg", "tk", "tf", "sk"].contains(class)).collect::<Vec<_>>().join(", ");
    let (note, note_de) = if unread.is_empty() { (String::new(), String::new()) } else { (format!(" Meaning not confirmed: {unread}."), format!(" Bedeutung nicht bestätigt: {unread}.")) };
    let entered = |choices: &[InputChoice], value: &str| if value.is_empty() { loc("not entered", "nicht eingegeben") } else { choices::label(choices, value) };
    let application = entered(choices::APPLICATION, &layer.application_type);
    let accepted = choices::labels(choices::APPLICATION, required.iter().copied());
    let classes = [(choices::COMPRESSIVE, &layer.compressive_class), (choices::WATER, &layer.water_class), (choices::TENSILE, &layer.tensile_class), (choices::ACOUSTIC, &layer.acoustic_class)].map(|(choices, value)| entered(choices, value));
    let classes = loc(&classes.each_ref().map(|class| class.en.as_str()).join("; "), &classes.each_ref().map(|class| class.de.as_str()).join("; "));
    let mut builder = CheckResult::assess(
        format!("din4108-10.app.{}.{}", element.id, layer.id),
        "DIN 4108-10",
        ClauseId::new("DIN 4108-10", "Table 1", "application"),
        subject.clone(),
        loc("Insulation application type", "Anwendungsgebiet Dämmstoff"),
    )
    .evidence_only(if ok_type { semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis } else { semio_s_plugin_norm_compliance::CheckStatus::Fail })
    .annex(AnnexChoice::De)
    .explanation(loc(
        &format!("Application type: {}. Classes: {}. Accepted in this position: {}. The minimum classes have not been compared with the printed standard, so the classes are not verified.{note}", application.en, classes.en, accepted.en),
        &format!("Anwendungsgebiet: {}. Klassen: {}. An dieser Stelle zulässig: {}. Die Mindestklassen sind nicht mit der gedruckten Norm abgeglichen, die Klassen sind daher nicht nachgewiesen.{note_de}", application.de, classes.de, accepted.de),
    ));
    if !insulation {
        builder = builder.remedy(Remedy::one_of(
            SubjectRef::new(&layer.id, layer_field_path(&element.id, &layer.id, "applicationType"), loc(&format!("Layer {}", layer.id), &format!("Schicht {}", layer.id))),
            vec![String::new()],
            loc(
                "Clear DIN 4108-10 application tags on non-insulation layers.",
                "DIN-4108-10-Anwendungsmarkierungen bei Nicht-Dämmstoffen leeren.",
            ),
        ));
    }
    if !ok_type {
        builder = builder.remedy(Remedy::one_of(
            SubjectRef::new(&layer.id, layer_field_path(&element.id, &layer.id, "applicationType"), loc(&format!("Layer {}", layer.id), &format!("Schicht {}", layer.id))),
            required.iter().map(|c| (*c).to_string()).collect(),
            loc(&format!("Set the application type to one of these: {}.", accepted.en), &format!("Eines dieser Anwendungsgebiete wählen: {}.", accepted.de)),
        ));
    }
    builder.build()
}

/// 📋 Application types published in the catalogue Table 1 view.
pub const CATALOGUE_APPLICATION_TYPES: &[&str] = &[
    "WAP", "WAB", "WAA", "DAD", "DAA", "DEO", "DES", "WZ", "WI", "PW", "PB",
];

/// 📋 Catalogue row: (application, min compressive, min water, min tensile, min acoustic) as recorded in the program, not compared with the printed standard.
pub fn application_property_row(app: &'static str) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
    (app, min_compressive_for(app), min_water_for(app), min_tensile_for(app), min_acoustic_for(app))
}
// #endregion 🔖️Part10
//#endregion 🔖️ComplianceHelpers
