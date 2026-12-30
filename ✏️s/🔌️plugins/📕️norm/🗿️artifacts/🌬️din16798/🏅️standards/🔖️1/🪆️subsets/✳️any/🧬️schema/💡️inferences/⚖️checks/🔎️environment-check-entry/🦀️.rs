//! 🔎️ DIN EN 16798 environment check entry: duplicate ids and the complete building evaluation.

use super::*;

/// 🗣️ How the rows of one list are named in the sentences about their identifiers.
struct RowWords {
    many: (&'static str, &'static str),
    every: (&'static str, &'static str),
    one: (&'static str, &'static str),
    title: (&'static str, &'static str),
}

const ROOM_WORDS: RowWords = RowWords { many: ("rooms", "Räume"), every: ("every room", "jeder Raum"), one: ("one of the rooms", "einem der Räume"), title: ("Unique identifiers of the rooms", "Eindeutige Kennungen der Räume") };
const SYSTEM_WORDS: RowWords = RowWords {
    many: ("ventilation systems", "Lüftungsanlagen"),
    every: ("every ventilation system", "jede Lüftungsanlage"),
    one: ("one of the ventilation systems", "einer der Lüftungsanlagen"),
    title: ("Unique identifiers of the ventilation systems", "Eindeutige Kennungen der Lüftungsanlagen"),
};

/// 🔗 Fail when several rows of a list carry the same identifier; `rows` holds the identifier and the name of each.
fn push_duplicate_ids(report: &mut CheckReport, annex: AnnexChoice, table: &str, words: &RowWords, rows: &[(&str, &str)], path_for: &dyn Fn(&str) -> String) {
    let mut named = std::collections::BTreeMap::<&str, Vec<&str>>::new();
    for &(id, name) in rows {
        named.entry(id).or_default().push(name);
    }
    for (id, names) in named.iter().filter(|(_, names)| names.len() > 1) {
        let count = names.len();
        let title = || loc(words.title.0, words.title.1);
        let subject = SubjectRef::new(*id, path_for(id), title());
        let mut options: Vec<String> = ["-2", "-b", "-unique"].iter().map(|suffix| format!("{id}{suffix}")).filter(|candidate| !named.contains_key(candidate.as_str())).take(2).collect();
        if options.is_empty() {
            options.push(format!("{id}-renamed"));
        }
        let free = options[0].clone();
        let listed = names.iter().map(|name| format!("«{name}»")).collect::<Vec<_>>().join(", ");
        report.push(
            CheckResult::assess(
                format!("din16798.integrity.duplicate.{table}.{id}"),
                "DIN EN 16798 integrity",
                ClauseId::new("EN 16798-1", "§5", "identity"),
                subject.clone(),
                title(),
            )
            .annex(annex)
            .explanation(loc(
                format!("{count} {} share the identifier «{id}»: {listed}. {} needs an identifier of its own.", words.many.0, capitalised(words.every.0)),
                format!("{count} {} tragen dieselbe Kennung «{id}»: {listed}. {} braucht eine eigene Kennung.", words.many.1, capitalised(words.every.1)),
            ))
            .status(CheckStatus::Fail)
            .remedy(Remedy::one_of(
                subject,
                options,
                loc(
                    format!("Give {} another identifier, such as «{free}».", words.one.0),
                    format!("{} eine andere Kennung geben, zum Beispiel «{free}».", capitalised(words.one.1)),
                ),
            ))
            .build(),
        );
    }
}

fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// 🏷️ One choice field with the recorded text, whether that text is recognised and the value assessed otherwise.
pub(super) struct Choice<'a> {
    field: &'static ChoiceField,
    value: &'a str,
    known: bool,
    assumed: &'static str,
}

/// 🏷️ The choice fields of a zone whose parsers fall back to a default.
pub(super) fn zone_choices(zone: &ZoneDocument) -> [Choice<'_>; 5] {
    [
        Choice { field: &USAGE_TYPE, value: &zone.usage_type, known: parse_usage(&zone.usage_type) != OccupancyType::Office || zone.usage_type.eq_ignore_ascii_case("office"), assumed: "office" },
        Choice { field: &COMFORT_CATEGORY, value: &zone.comfort_category, known: parse_category(&zone.comfort_category) != ComfortCategory::II || matches!(zone.comfort_category.trim().to_ascii_uppercase().as_str(), "II" | "2"), assumed: "II" },
        Choice { field: &POLLUTION_CLASS, value: &zone.pollution_class, known: parse_pollution(&zone.pollution_class) != PollutionClass::Low || zone.pollution_class.eq_ignore_ascii_case("low"), assumed: "low" },
        Choice { field: &COMFORT_MODEL, value: &zone.comfort_model, known: ComfortModel::parse(&zone.comfort_model).as_str() == zone.comfort_model.trim(), assumed: "fixed_hvac" },
        Choice { field: &VENT_METHOD, value: &zone.vent_method, known: VentMethod::parse(&zone.vent_method).as_str() == zone.vent_method.trim(), assumed: "method_1_perceived_air_quality" },
    ]
}

/// 🏷️ The choice fields of a ventilation system whose parsers fall back to a default.
pub(super) fn vent_choices(vent: &VentSystemDocument) -> [Choice<'_>; 2] {
    [
        Choice { field: &SYSTEM_TYPE, value: &vent.system_type, known: VentSystemType::parse(&vent.system_type).as_str() == vent.system_type.trim(), assumed: "central_mech" },
        Choice { field: &ODA_CLASS, value: &vent.oda_class, known: ODA_CLASS.words.iter().any(|class| class.value.eq_ignore_ascii_case(&vent.oda_class)), assumed: "ODA2" },
    ]
}

/// 🏷️ Names every choice field of `owner` whose text is missing or unknown, so the value assessed in its place is never silent.
pub(super) fn push_unrecognised(out: &mut Vec<CheckResult>, annex: AnnexChoice, owner: &LocalizedCopy, choices: &[Choice<'_>], subject: impl Fn(&str, LocalizedCopy) -> SubjectRef) {
    for choice in choices.iter().filter(|choice| !choice.known) {
        let field = choice.field;
        let target = subject(field.field, loc(format!("{}: {}", owner.en, field.en), format!("{}: {}", owner.de, field.de)));
        let assumed = field.named(choice.assumed);
        let listed = field.listed();
        let (missing_en, missing_de) = match choice.value.trim() {
            "" => (format!("{} is not entered.", field.en), format!("{} ist nicht eingetragen.", field.de)),
            value => (format!("{}: «{value}» is not one of the choices.", field.en), format!("{}: «{value}» steht nicht zur Auswahl.", field.de)),
        };
        out.push(CheckResult::assess(
            format!("din16798.integrity.unrecognised.{}.{}", field.field, target.entity_id), "DIN EN 16798 integrity", ClauseId::new("EN 16798-1", "§5", "input"),
            target.clone(), loc(field.en, field.de),
        ).annex(annex).evidence_only(CheckStatus::UnverifiedBasis).explanation(loc(
            format!("{}. {missing_en} The other checks assume «{}» until a value is chosen.", owner.en, assumed.en),
            format!("{}. {missing_de} Die übrigen Nachweise nehmen «{}» an, bis ein Wert gewählt ist.", owner.de, assumed.de),
        )).remedy(Remedy::one_of(target, field.options(), loc(
            format!("Choose one of: {}.", listed.en),
            format!("Einen dieser Werte wählen: {}.", listed.de),
        ))).build());
    }
}

/// ✅️ The complete DIN EN 16798 evaluation in the order of its parts: unique ids, the empty-zones verdict, every zone, every ventilation system and the building envelope.
pub fn check_full_environment(doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot) -> CheckReport {
    check_scoped(doc, Scope::All)
}

/// 🧮️ The part of the evaluation `scope` selects: the unique-id integrity, the empty-zones verdict, one zone, one ventilation system or the envelope; the units of the incremental evaluation fold to exactly [`check_full_environment`].
pub fn check_scoped(doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot, scope: Scope<'_>) -> CheckReport {
    let annex = annex_params::AnnexParams::for_choice(doc.annex);
    let mut report = CheckReport::default();
    if scope.part("integrity") {
        let rooms: Vec<(&str, &str)> = doc.zones.iter().map(|zone| (zone.id.as_str(), zone.name.as_str())).collect();
        let systems: Vec<(&str, &str)> = doc.vent_systems.iter().map(|vent| (vent.id.as_str(), vent.name.as_str())).collect();
        push_duplicate_ids(&mut report, doc.annex, "zones", &ROOM_WORDS, &rooms, &|id| format!("zones[id={id}].id"));
        push_duplicate_ids(&mut report, doc.annex, "ventSystems", &SYSTEM_WORDS, &systems, &|id| format!("ventSystems[id={id}].id"));
    }
    if doc.zones.is_empty() && scope.part("zones-none") {
        report.push(CheckResult::assess(
            "din16798.zones.empty", "DIN EN 16798-1", ClauseId::new("EN 16798-1", "§7", "scope"),
            SubjectRef::whole(loc("Building", "Gebäude")),
            loc("Zone inventory", "Zonenverzeichnis"),
        ).not_applicable(loc("No zones defined.", "Keine Zonen definiert.")).annex(doc.annex).build());
    }
    for (zi, zone) in doc.zones.iter().enumerate().filter(|(zi, _)| scope.admits("zones", *zi)) {
        let checks = comfort_choice::review_comfort_choice(doc.annex, zone, evaluate_zone(doc, zi, zone, &annex), |fixed| evaluate_zone(doc, zi, fixed, &annex));
        report.extend(missing_inputs::review_zone(doc, zone, checks));
    }
    for (vi, vent) in doc.vent_systems.iter().enumerate().filter(|(vi, _)| scope.admits("ventSystems", *vi)) {
        report.extend(missing_inputs::review_vent(doc, vent, evaluate_vent(doc, vi, vent, &annex)));
    }
    if scope.part("envelope") {
        report.extend(evaluate_envelope(doc, &annex));
    }
    report
}
