use super::*;

#[test]
fn every_choice_is_applied_or_refused() {
    let view = ResultsViewState::default();
    assert_eq!(with_choice(&view, "section", "peaks").expect("section").section, "peaks");
    assert_eq!(with_choice(&view, "electricityPerKwh", "0,31").expect("decimal comma").electricity_per_kwh, 0.31);
    assert_eq!(with_choice(&view, "electricityPerKwh", "").expect("cleared").electricity_per_kwh, 0.0);
    assert_eq!(with_choice(&view, "span", "week").expect("span").span, "week");
    for (field, value) in [("electricityPerKwh", "-1"), ("electricityPerKwh", "abc"), ("span", "decade"), ("zone", "-2"), ("unknown", "1")] {
        assert_eq!(with_choice(&view, field, value), None, "{field}={value}");
    }
}

#[test]
fn a_factor_is_set_only_by_entry_or_by_a_named_preset() {
    use crate::results::ledger::{Carrier, FactorKind, FactorSource, Factors};
    let factors = |view: &ResultsViewState| Factors::from_text(&view.factors).expect("factor set");
    let view = ResultsViewState::default();
    assert_eq!(factors(&view), Factors::default(), "none is assumed");
    let entered = with_choice(&view, "primaryFactor.electricity", "2,5").expect("decimal comma");
    assert_eq!(factors(&entered).get(FactorKind::PrimaryEnergy, Carrier::Electricity).map(|factor| (factor.value, factor.source)), Some((2.5, FactorSource::Entered)));
    assert_eq!(factors(&with_choice(&entered, "primaryFactor.electricity", "").expect("cleared")), Factors::default());
    let preset = with_choice(&view, "factorPreset", "gmodg9").expect("preset");
    assert_eq!(factors(&preset).get(FactorKind::Emission, Carrier::NaturalGas).map(|factor| (factor.value, factor.source)), Some((240.0, FactorSource::GmodgAnnex9)));
    assert_eq!(with_choice(&preset, "factorPreset", "clear").expect("cleared").factors, "");
    for (field, value) in [("primaryFactor.electricity", "-1"), ("primaryFactor.wood", "1"), ("factorPreset", "entered"), ("factorPreset", "guess")] {
        assert_eq!(with_choice(&view, field, value), None, "{field}={value}");
    }
}

#[test]
fn kept_runs_round_trip_through_the_window_config() {
    let run = Comparable { values: std::array::from_fn(|index| index as f64 + 0.25) };
    let view = ResultsViewState { kept: kept_text(&[("#1".to_string(), run), ("#2".to_string(), run)]), ..ResultsViewState::default() };
    assert_eq!(kept_runs(&view), vec![("#1".to_string(), run), ("#2".to_string(), run)]);
    assert!(kept_runs(&ResultsViewState { kept: "#1:1,2".into(), ..ResultsViewState::default() }).is_empty());
}

#[test]
fn every_section_and_verb_is_named_in_english_and_german() {
    for section in Section::ALL {
        assert_eq!(Section::from_id(section.id()), section);
        assert!(!section.label(Locale::En).is_empty() && !section.label(Locale::De).is_empty());
    }
    assert_eq!(actions().len(), 4);
}

#[test]
fn without_results_every_section_still_renders_and_prices_stay_editable() {
    let snapshot = EnergyModelSnapshot::from_model(&crate::examples::demo::model()).expect("admissible model");
    for section in Section::ALL {
        for locale in [Locale::En, Locale::De] {
            let view = ResultsViewState { section: section.id().into(), ..ResultsViewState::default() };
            render(None, &EnergyModelConfig::default(), &view, None, &snapshot, None, &TreeWindows::unhosted(), locale).unwrap_or_else(|error| panic!("{}: {error:?}", section.id()));
        }
    }
}

#[test]
fn entered_figures_show_the_readers_decimal_mark_and_read_back() {
    let view = with_choice(&ResultsViewState::default(), "electricityPerKwh", "0.315").expect("decimal point");
    for (locale, shown) in [(Locale::En, "0.315"), (Locale::De, "0,315")] {
        assert_eq!(report::entry(view.electricity_per_kwh, locale), shown);
        assert_eq!(with_choice(&ResultsViewState::default(), "electricityPerKwh", shown).expect("read back").electricity_per_kwh, 0.315);
    }
}

#[test]
fn a_chart_is_described_by_a_sentence_in_one_language() {
    assert_eq!(chart_description("Heating", 2, "Month", 12, "Monthly end use", Locale::En), "Chart “Heating” with 2 data series along the axis “Month”. The table “Monthly end use” below lists its figures, number of rows: 12.");
    assert_eq!(chart_description("Heizen", 2, "Monat", 12, "Monatsverbrauch", Locale::De), "Diagramm „Heizen“ mit 2 Datenreihe(n) entlang der Achse „Monat“. Die Tabelle „Monatsverbrauch“ darunter nennt die Werte, Anzahl der Zeilen: 12.");
}
